use crate::{Plan, Product, RenderOptions, line::Plot};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn run(cmd: &mut Command) -> Result<Vec<u8>> {
    let program = cmd.get_program().to_string_lossy().into_owned();
    let result = cmd
        .output()
        .with_context(|| format!("cannot start {program}"))?;
    if !result.status.success() {
        let log = [result.stdout, result.stderr].concat();
        let tail = &log[log.len().saturating_sub(2400)..];
        bail!(
            "{program} failed ({}): {}",
            result.status,
            String::from_utf8_lossy(tail)
        );
    }
    Ok(result.stdout)
}

fn check(dir: &Path, name: &str) -> Result<()> {
    let path = dir.join(name);
    ensure!(
        path.is_file() && path.metadata()?.len() > 0,
        "missing or empty {name}"
    );
    Ok(())
}

fn origin(plot: &Plot, dir: &Path) -> Result<Value> {
    let input = tempfile::tempdir()?;
    let script = input.path().join("origin.py");
    fs::write(&script, include_str!("../bridge/origin.py"))?;
    fs::write(input.path().join("line.json"), serde_json::to_vec(plot)?)?;
    let bin = env::var_os("ATMAPLOT_ORIGINPILOT").unwrap_or_else(|| "originpilot".into());
    let data = run(Command::new(bin)
        .args(["run-py", "--engine", "originpro", "--script-file"])
        .arg(script)
        .arg("--out-dir")
        .arg(dir)
        .args([
            "--base-name",
            "figure",
            "--expect-layers",
            "1",
            "--timeout",
            "180",
        ]))?;
    let r: Value = serde_json::from_slice(&data).context("invalid OriginPilot receipt")?;
    let result = &r["result"];
    ensure!(
        r["ok"] == true
            && r["windows"]["reopened"].as_u64().unwrap_or(0) > 0
            && result["verified_rows"] == plot.rows()
            && result["plot_counts"] == json!([plot.count()])
            && result["verification"]["legends_inside"] == true
            && result["verification"]["line_datasets"]
                .as_array()
                .map(Vec::len)
                == Some(plot.count()),
        "OriginPilot could not verify the saved worksheet, curves and legend"
    );
    check(dir, "figure.opju")?;
    Ok(
        json!({"origin_version":result["origin_version"],"verified_rows": result["verified_rows"],
        "plot_counts":result["plot_counts"], "verification":result["verification"],
        "audit":r["audit"]["status"],"audit_counts":r["audit"]["report"]["counts"]}),
    )
}

fn latex(dir: &Path) -> Result<()> {
    let build = tempfile::tempdir()?;
    fs::copy(dir.join("figure.tex"), build.path().join("figure.tex"))?;
    run(Command::new("xelatex").current_dir(build.path()).args([
        "-no-shell-escape",
        "-interaction=nonstopmode",
        "-halt-on-error",
        "figure.tex",
    ]))?;
    let log = fs::read_to_string(build.path().join("figure.log"))?;
    ensure!(
        !log.contains("Missing character:"),
        "XeLaTeX reported a missing glyph"
    );
    fs::copy(build.path().join("figure.pdf"), dir.join("figure.pdf"))?;
    run(Command::new("pdftocairo").current_dir(dir).args([
        "-png",
        "-singlefile",
        "-r",
        "600",
        "figure.pdf",
        "figure",
    ]))?;
    Ok(())
}

fn drawio_bin() -> OsString {
    if let Some(exe) = env::var_os("ATMAPLOT_DRAWIO") {
        return exe;
    }
    if let Some(dir) = env::var_os("ProgramFiles") {
        let exe = PathBuf::from(dir).join("draw.io/draw.io.exe");
        if exe.is_file() {
            return exe.into();
        }
    }
    "drawio".into()
}

fn drawio(dir: &Path, outline_text: bool) -> Result<()> {
    for format in ["svg", "pdf", "png"] {
        if outline_text && format == "svg" {
            continue;
        }
        let mut command = Command::new(drawio_bin());
        command.args(["--export", "--format", format, "--border", "24"]);
        match format {
            "png" => command.args(["--width", "3307"]),
            "pdf" => command.arg("--crop"),
            _ => &mut command,
        };
        run(command
            .arg("--output")
            .arg(dir.join(format!("figure.{format}")))
            .arg(dir.join("figure.drawio")))?;
        check(dir, &format!("figure.{format}"))?;
    }
    Ok(())
}

pub fn render(plan: Plan, out: &Path, options: RenderOptions) -> Result<()> {
    let source_only = options.source_only;
    let svg_from_pdf = options.outline_text || matches!(plan.product, Product::Tikz(_));
    let out = std::path::absolute(out)?;
    let parent = out.parent().context("output needs a directory name")?;
    fs::create_dir_all(parent)?;
    let stage = tempfile::Builder::new()
        .prefix(".atmaplot-")
        .tempdir_in(parent)?;
    let dir = stage.path();
    let mut report = json!({"layout":plan.decision, "source_only":source_only});
    if plan.decision.conflicts[plan.decision.choice] > 0 {
        eprintln!("Review the chosen layout: every candidate has geometric conflicts.");
        report["review"] = json!("layout_conflicts");
    }
    match plan.product {
        Product::Origin(plot) => {
            ensure!(
                !source_only,
                "line figures require OriginPilot and an editable OPJU"
            );
            let receipt = origin(&plot, dir)?;
            if receipt["audit"] == "review" {
                eprintln!(
                    "OriginPilot requested visual review: {}",
                    receipt["audit_counts"]
                );
            }
            report["origin"] = receipt;
        }
        Product::Tikz(tex) => {
            fs::write(dir.join("figure.tex"), tex)?;
            if !source_only {
                latex(dir)?;
            }
        }
        Product::Drawio(xml) => {
            fs::write(dir.join("figure.drawio"), xml)?;
            if !source_only {
                drawio(dir, options.outline_text)?;
            }
        }
    }
    if !source_only {
        if svg_from_pdf {
            run(Command::new("pdftocairo").current_dir(dir).args([
                "-svg",
                "figure.pdf",
                "figure.svg",
            ]))?;
            report["svg_source"] = json!("figure.pdf");
        }
        for name in ["figure.png", "figure.svg", "figure.pdf"] {
            check(dir, name)?;
        }
    }
    fs::write(dir.join("report.json"), serde_json::to_vec_pretty(&report)?)?;
    ensure!(!out.try_exists()?, "output appeared during render");
    fs::rename(dir, &out).context("cannot publish figure directory")?;
    let _ = stage.keep();
    Ok(())
}
