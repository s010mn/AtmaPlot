mod drawio;
mod flow;
mod line;
mod mechanism;
mod output;
mod policy;

use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Parser)]
#[command(version, about = "Plan and render editable scientific figures")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Score layout candidates without opening a graphics application.
    Plan { spec: PathBuf },
    /// Create a new directory with native files and previews.
    Render {
        spec: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[command(flatten)]
        options: RenderOptions,
    },
    /// Check a suite of layout regressions without rendering.
    Replay { suite: PathBuf },
}

#[derive(clap::Args)]
struct RenderOptions {
    /// Write only .drawio or .tex and the decision report.
    #[arg(long)]
    source_only: bool,
    /// Convert PDF glyphs to SVG paths using pdftocairo.
    #[arg(long, conflicts_with = "source_only")]
    outline_text: bool,
}

#[derive(Default, Clone)]
pub struct Geometry {
    pub boxes: Vec<[f64; 4]>,
    pub segments: Vec<[f64; 4]>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Figure {
    Line(line::Line),
    Mechanism(mechanism::Mechanism),
    Flow(drawio::Flow),
}

enum Product {
    Origin(line::Plot),
    Tikz(String),
    Drawio(String),
}

struct Plan {
    decision: policy::Decision,
    product: Product,
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let bytes = fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
    serde_json::from_slice(bytes.strip_prefix(&[239, 187, 191]).unwrap_or(&bytes))
        .with_context(|| format!("invalid input {}", path.display()))
}

fn plan(spec: &Path) -> Result<Plan> {
    let (decision, product) = match read::<Figure>(spec)? {
        Figure::Line(line) => {
            let mut plot = line.load(spec.parent().unwrap())?;
            let (decision, corner) = policy::pick("line", plot.candidates())?;
            plot.legend = corner;
            (decision, Product::Origin(plot))
        }
        Figure::Mechanism(mechanism) => {
            let (decision, tex) = policy::pick("mechanism", mechanism.candidates()?)?;
            (decision, Product::Tikz(tex))
        }
        Figure::Flow(flow) => {
            let (decision, xml) = policy::pick("flow", flow.candidates()?)?;
            (decision, Product::Drawio(xml))
        }
    };
    Ok(Plan { decision, product })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    spec: PathBuf,
    kind: String,
    baseline_min_conflicts: u64,
    max_conflicts: u64,
}

fn replay(suite: &Path) -> Result<()> {
    let cases = read::<Vec<Case>>(suite)?;
    ensure!(!cases.is_empty(), "empty regression suite");
    let mut failures = 0;
    for case in &cases {
        let path = suite.parent().unwrap().join(&case.spec);
        match plan(&path) {
            Ok(Plan { decision: d, .. }) => {
                let passed = d.kind == case.kind
                    && d.conflicts[0] >= case.baseline_min_conflicts
                    && d.conflicts[d.choice] <= case.max_conflicts;
                println!(
                    "{}  {}  conflicts {} -> {}  candidate {}",
                    if passed { "PASS" } else { "FAIL" },
                    case.spec.display(),
                    d.conflicts[0],
                    d.conflicts[d.choice],
                    d.choice
                );
                failures += usize::from(!passed);
            }
            Err(e) => {
                eprintln!("FAIL  {}  {e:#}", case.spec.display());
                failures += 1;
            }
        }
    }
    ensure!(failures == 0, "{failures} of {} cases failed", cases.len());
    Ok(())
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Plan { spec } => {
            println!("{}", serde_json::to_string_pretty(&plan(&spec)?.decision)?);
        }
        Command::Render { spec, out, options } => {
            ensure!(
                !out.try_exists()?,
                "output already exists: {}",
                out.display()
            );
            output::render(plan(&spec)?, &out, options)?;
            println!("{}", out.join("report.json").display());
        }
        Command::Replay { suite } => replay(&suite)?,
    }
    Ok(())
}
