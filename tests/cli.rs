use roxmltree::Document;
use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_atmaplot"))
}

fn successful(out: Output) -> String {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn render(spec: &Path, out: &Path) -> Output {
    cli()
        .arg("render")
        .arg(spec)
        .arg("-o")
        .arg(out)
        .arg("--source-only")
        .env("ATMAPLOT_ORIGINPILOT", "invalid-origin-host")
        .env("ATMAPLOT_DRAWIO", "invalid-drawio-host")
        .output()
        .unwrap()
}

#[test]
fn replay_demands_both_a_real_baseline_and_a_clean_layout() {
    let output = successful(
        cli()
            .args(["replay", "examples/replay.json"])
            .output()
            .unwrap(),
    );
    assert_eq!(output.lines().filter(|s| s.starts_with("PASS")).count(), 7);
    for case in ["rising.json", "crossing.json", "mechanism.json"] {
        assert!(output.contains(&format!("{case}  conflicts 1 -> 0")));
    }
    let dir = tempfile::tempdir().unwrap();
    let suite = dir.path().join("negative.json");
    fs::write(
        &suite,
        serde_json::to_vec(&json!([{
            "spec":Path::new("examples/line.json").canonicalize().unwrap(),
            "kind":"line","baseline_min_conflicts":1,"max_conflicts":0
        }]))
        .unwrap(),
    )
    .unwrap();
    let out = cli().arg("replay").arg(&suite).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("FAIL"));
}

#[test]
fn horizontal_reference_moves_the_legend_and_must_be_in_range() {
    let spec = "examples/horizontal.json";
    let output = successful(cli().args(["plan", spec]).output().unwrap());
    let layout: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(layout["choice"], 2);
    let mut figure: Value = serde_json::from_str(&fs::read_to_string(spec).unwrap()).unwrap();
    figure["y_refs"] = json!([1.1]);
    let dir = tempfile::tempdir().unwrap();
    let invalid = dir.path().join("outside.json");
    fs::copy("examples/rising.csv", dir.path().join("rising.csv")).unwrap();
    fs::write(&invalid, figure.to_string()).unwrap();
    let output = cli().arg("plan").arg(invalid).output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("reference outside y range"));
}

#[test]
#[ignore = "requires OriginPro and OriginPilot"]
fn exported_legend_stays_below_the_horizontal_reference() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("line");
    successful(
        cli()
            .args(["render", "examples/horizontal.json", "-o"])
            .arg(&out)
            .output()
            .unwrap(),
    );
    let svg = fs::read_to_string(out.join("figure.svg")).unwrap();
    let doc = Document::parse_with_options(
        &svg,
        roxmltree::ParsingOptions {
            allow_dtd: true,
            ..Default::default()
        },
    )
    .unwrap();
    let view: Vec<_> = doc
        .root_element()
        .attribute("viewBox")
        .unwrap()
        .split([',', ' '])
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<f64>().unwrap())
        .collect();
    let legend = doc
        .descendants()
        .find(|n| n.has_tag_name("tspan") && n.text().is_some_and(|s| s.trim() == "Response"))
        .unwrap()
        .parent()
        .unwrap();
    let x = legend.attribute("x").unwrap().parse::<f64>().unwrap();
    let y = legend.attribute("y").unwrap().parse::<f64>().unwrap();
    assert!(x > view[0] + view[2] / 2. && y > view[1] + view[3] / 2.);
}

#[test]
fn five_short_steps_fit_in_one_row() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("chain");
    successful(render(Path::new("examples/chain.json"), &out));
    let source = fs::read_to_string(out.join("figure.drawio")).unwrap();
    let doc = Document::parse(&source).unwrap();
    let boxes = doc
        .descendants()
        .filter(|n| n.has_tag_name("mxGeometry") && n.has_attribute("x"))
        .map(|n| {
            let number = |k: &str| n.attribute(k).unwrap().parse::<f64>().unwrap();
            (number("x"), number("y"), number("width"))
        })
        .collect::<Vec<_>>();
    assert_eq!(boxes.len(), 5);
    for pair in boxes.windows(2) {
        assert_eq!(pair[0].1, pair[1].1);
        assert!(pair[0].0 + pair[0].2 < pair[1].0);
    }
}

#[test]
fn native_flow_keeps_the_edges_attached_when_reordered() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("流 程");
    successful(render(Path::new("examples/crossing.json"), &out));
    let file = out.join("figure.drawio");
    let source = fs::read_to_string(&file).unwrap();
    let graph = Document::parse(&source).unwrap();
    let cell = |id| {
        graph
            .descendants()
            .find(|c| c.attribute("id") == Some(id))
            .unwrap()
    };
    assert_eq!(cell("n0").attribute("value"), Some("压力记录"));
    assert_eq!(cell("n3").attribute("value"), Some("压力校验"));
    let edges: Vec<_> = graph
        .descendants()
        .filter(|n| n.attribute("edge") == Some("1"))
        .map(|n| {
            (
                n.attribute("source").unwrap(),
                n.attribute("target").unwrap(),
            )
        })
        .collect();
    assert_eq!(edges, [("n0", "n3"), ("n1", "n2")]);
    assert!(!out.join("figure.opju").exists());
    assert!(
        !render(Path::new("examples/flow.json"), &out)
            .status
            .success()
    );
    assert_eq!(fs::read_to_string(file).unwrap(), source);
}

#[test]
fn source_only_tikz_uses_the_selected_position() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("mechanism");
    successful(render(Path::new("examples/mechanism.json"), &out));
    let tex = fs::read_to_string(out.join("figure.tex")).unwrap();
    assert!(tex.contains("ellipse") && tex.contains("(27.0000,39.0000) {缝宽}"));
    assert!(!tex.contains("(27.0000,35.0000) {缝宽}"));
    assert!(!out.join("figure.opju").exists());
}

#[test]
fn xml_labels_round_trip_as_text() {
    let dir = tempfile::tempdir().unwrap();
    let spec = dir.path().join("flow.json");
    let label = r#"A&B <"x">"#;
    fs::write(
        &spec,
        json!({"kind":"flow","nodes":[{"id":"aa","label":label}],"edges":[]}).to_string(),
    )
    .unwrap();
    let out = dir.path().join("out");
    successful(render(&spec, &out));
    let source = fs::read_to_string(out.join("figure.drawio")).unwrap();
    assert!(
        Document::parse(&source)
            .unwrap()
            .descendants()
            .any(|c| c.attribute("value") == Some(label))
    );
}

#[test]
fn csv_is_relative_to_spec_and_never_silently_repaired() {
    let dir = tempfile::tempdir().unwrap();
    let spec = dir.path().join("试验.json");
    let csv = dir.path().join("rising.csv");
    fs::copy("examples/rising.json", &spec).unwrap();
    fs::copy("examples/rising.csv", &csv).unwrap();
    let result = successful(cli().arg("plan").arg(&spec).output().unwrap());
    let d: Value = serde_json::from_str(&result).unwrap();
    assert_eq!(d["choice"], 1);
    let out = dir.path().join("out");
    assert!(!render(&spec, &out).status.success());
    assert!(!out.exists());
    for input in [
        "x,response\n0,0\n1,NaN\n",
        "x,response\n0,0\n1,\n",
        "x,x\n0,0\n1,1\n",
        "x,response\n0,0\n1,2\n",
    ] {
        fs::write(&csv, input).unwrap();
        let result = cli().arg("plan").arg(&spec).output().unwrap();
        assert!(!result.status.success(), "accepted {input}");
    }
}

#[test]
fn outline_text_requires_previews() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");
    let output = cli()
        .args([
            "render",
            "examples/flow.json",
            "--outline-text",
            "--source-only",
            "-o",
        ])
        .arg(&out)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("--outline-text"));
    assert!(!out.exists());
}

#[test]
#[ignore = "requires draw.io Desktop and pdftocairo"]
fn outlined_flow_keeps_editable_labels_and_exports_paths() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");
    successful(
        cli()
            .args(["render", "examples/flow.json", "--outline-text", "-o"])
            .arg(&out)
            .output()
            .unwrap(),
    );
    let source = fs::read_to_string(out.join("figure.drawio")).unwrap();
    assert!(source.contains("停泵压力记录"));
    let svg = fs::read_to_string(out.join("figure.svg")).unwrap();
    let document = Document::parse(&svg).unwrap();
    assert!(document.descendants().any(|n| n.has_tag_name("path")));
    assert!(
        !document
            .descendants()
            .any(|n| n.has_tag_name("text") || n.has_tag_name("image"))
    );
}

#[test]
fn failed_renderer_does_not_publish_a_partial_directory() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");
    let output = cli()
        .args(["render", "examples/flow.json", "-o"])
        .arg(&out)
        .env("ATMAPLOT_DRAWIO", dir.path().join("no-app"))
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("no-app"));
    assert!(!out.exists());
}
