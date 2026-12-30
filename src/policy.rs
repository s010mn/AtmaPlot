use crate::Geometry;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    fmt::Write as _,
    fs,
    io::Write as _,
    process::{Command, Stdio},
};

#[derive(Deserialize, Serialize, Debug)]
pub struct Decision {
    #[serde(skip_deserializing)]
    pub kind: &'static str,
    pub choice: usize,
    pub scores: Vec<u64>,
    pub conflicts: Vec<u64>,
}

fn rows(data: &[[f64; 4]], buf: &mut String) -> Result<()> {
    buf.push('(');
    for &[a, b, c, d] in data {
        ensure!(
            [a, b, c, d].iter().all(|n| n.is_finite()),
            "non-finite layout"
        );
        write!(buf, "({a:e} {b:e} {c:e} {d:e})")?;
    }
    buf.push(')');
    Ok(())
}

pub fn pick<T>(kind: &'static str, mut options: Vec<(Geometry, T)>) -> Result<(Decision, T)> {
    ensure!(!options.is_empty(), "no feasible layout");
    let mut input = format!("(1 :{kind} (");
    for (g, _) in &options {
        input.push('(');
        rows(&g.boxes, &mut input)?;
        rows(&g.segments, &mut input)?;
        input.push(')');
    }
    input.push_str("))\n");
    let temp = tempfile::tempdir()?;
    let script = temp.path().join("policy.lisp");
    fs::write(&script, include_str!("../lisp/policy.lisp"))?;
    let mut child =
        Command::new(std::env::var_os("ATMAPLOT_SBCL").unwrap_or_else(|| "sbcl".into()))
            .arg("--script")
            .arg(&script)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("cannot run SBCL. Install SBCL or set ATMAPLOT_SBCL to its executable")?;
    let wrote = child.stdin.take().unwrap().write_all(input.as_bytes());
    let output = child.wait_with_output()?;
    ensure!(
        output.status.success(),
        "SBCL policy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    wrote?;
    let mut d: Decision = serde_json::from_slice(&output.stdout).context("invalid policy reply")?;
    d.kind = kind;
    ensure!(
        d.choice < options.len()
            && d.scores.len() == options.len()
            && d.conflicts.len() == options.len(),
        "mismatched policy response"
    );
    let chosen = options.swap_remove(d.choice).1;
    Ok((d, chosen))
}
