use crate::Geometry;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    csv: PathBuf,
    x: String,
    series: Vec<Column>,
    xlabel: String,
    ylabel: String,
    xlim: Option<[f64; 3]>,
    ylim: Option<[f64; 3]>,
    #[serde(default)]
    x_refs: Vec<f64>,
    #[serde(default)]
    y_refs: Vec<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Column {
    column: String,
    label: String,
}

#[derive(Serialize)]
pub struct Plot {
    x: Vec<f64>,
    series: Vec<Series>,
    xlabel: String,
    ylabel: String,
    xlim: [f64; 3],
    ylim: [f64; 3],
    x_refs: Vec<f64>,
    y_refs: Vec<f64>,
    pub legend: &'static str,
}

#[derive(Serialize)]
struct Series {
    label: String,
    y: Vec<f64>,
}

fn title(s: &str) -> Result<()> {
    ensure!(
        !s.trim().is_empty()
            && !s.chars().any(char::is_control)
            && !s.contains(['\\', '$'])
            && !s.contains("%("),
        "expected plain Origin label"
    );
    Ok(())
}

fn limits(spec: Option<[f64; 3]>, values: impl Iterator<Item = f64>) -> Result<[f64; 3]> {
    let (low, high) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| {
        (a.min(x), b.max(x))
    });
    let [lo, hi, step] = spec.unwrap_or_else(|| {
        let pad = if high == low {
            (high.abs() * 0.05).max(0.5)
        } else {
            0.0
        };
        let span = high - low + 2.0 * pad;
        let power = 10.0_f64.powf((span / 5.0).log10().floor());
        let tick = [1., 2., 2.5, 5., 10.]
            .into_iter()
            .map(|s| s * power)
            .find(|s| *s >= span / 5.)
            .unwrap_or(span);
        let start = if low >= 0. && low <= 0.15 * span {
            0.
        } else {
            ((low - pad) / tick).floor() * tick
        };
        let end = ((high + pad) / tick).ceil() * tick;
        [start.min(low), end.max(high), tick]
    });
    ensure!(lo <= low && hi >= high, "axis would clip source data");
    ensure!(
        step.is_finite() && step > 0. && (1.0..=100.0).contains(&((hi - lo) / step)),
        "axis requires a finite range with 1 to 100 tick intervals"
    );
    Ok([lo, hi, step])
}

impl Line {
    pub fn load(self, base: &Path) -> Result<Plot> {
        ensure!((1..=4).contains(&self.series.len()), "choose 1 to 4 series");
        title(&self.xlabel)?;
        title(&self.ylabel)?;
        let mut reader = csv::Reader::from_path(base.join(&self.csv))
            .with_context(|| format!("cannot read {}", self.csv.display()))?;
        let header = reader.headers()?;
        ensure!(
            header.iter().collect::<HashSet<_>>().len() == header.len()
                && header.iter().all(|x| !x.trim().is_empty()),
            "duplicate or empty CSV headers"
        );
        let index = |s: &str| {
            header
                .iter()
                .position(|h| h == s)
                .with_context(|| format!("unknown column {s}"))
        };
        let mut indices = vec![index(&self.x)?];
        let mut series = Vec::new();
        for c in self.series {
            title(&c.label)?;
            let i = index(&c.column)?;
            ensure!(
                !indices.contains(&i) && !series.iter().any(|s: &Series| s.label == c.label),
                "duplicate series or axis column"
            );
            indices.push(i);
            series.push(Series {
                label: c.label,
                y: Vec::new(),
            });
        }
        let mut x = Vec::new();
        for (row, record) in reader.records().enumerate() {
            let record = record?;
            let number = |i: usize| {
                record[i]
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite())
                    .with_context(|| {
                        format!("invalid number at CSV record {}, column {}", row + 2, i + 1)
                    })
            };
            x.push(number(indices[0])?);
            for (s, &i) in series.iter_mut().zip(&indices[1..]) {
                s.y.push(number(i)?);
            }
        }
        ensure!(
            x.len() >= 2 && x.iter().any(|&v| v != x[0]),
            "need at least two distinct X values"
        );
        let xlim = limits(self.xlim, x.iter().copied())?;
        let ylim = limits(self.ylim, series.iter().flat_map(|s| s.y.iter().copied()))?;
        for (axis, refs, [lo, hi, _]) in [("x", &self.x_refs, xlim), ("y", &self.y_refs, ylim)] {
            ensure!(
                refs.iter().all(|r| (lo..=hi).contains(r)),
                "reference outside {axis} range"
            );
        }
        Ok(Plot {
            x,
            series,
            xlabel: self.xlabel,
            ylabel: self.ylabel,
            xlim,
            ylim,
            x_refs: self.x_refs,
            y_refs: self.y_refs,
            legend: "tr",
        })
    }
}

impl Plot {
    pub fn rows(&self) -> usize {
        self.x.len()
    }

    pub fn count(&self) -> usize {
        self.series.len()
    }

    pub fn candidates(&self) -> Vec<(Geometry, &'static str)> {
        let [x0, x1, _] = self.xlim;
        let [y0, y1, _] = self.ylim;
        let x = |v: f64| (v - x0) / (x1 - x0) * 100.;
        let y = |v: f64| (v - y0) / (y1 - y0) * 70.;
        let mut strokes = Vec::new();
        for s in &self.series {
            for (xs, ys) in self.x.windows(2).zip(s.y.windows(2)) {
                strokes.push([x(xs[0]), y(ys[0]), x(xs[1]), y(ys[1])]);
            }
        }
        for &v in &self.x_refs {
            strokes.push([x(v), 0., x(v), 70.]);
        }
        for &v in &self.y_refs {
            strokes.push([0., y(v), 100., y(v)]);
        }
        let width = 11.
            + self
                .series
                .iter()
                .map(|s| {
                    s.label
                        .chars()
                        .map(|c| if c.is_ascii() { 1.45 } else { 2.55 })
                        .sum::<f64>()
                })
                .fold(0.0, f64::max);
        let height = 2.0 + self.series.len() as f64 * 3.75;
        ["tr", "tl", "br", "bl"]
            .into_iter()
            .map(|pos| {
                let left = if pos.ends_with('r') { 97. - width } else { 3. };
                let bottom = if pos.starts_with('t') {
                    67.9 - height
                } else {
                    2.1
                };
                (
                    Geometry {
                        boxes: vec![[left, bottom, left + width, bottom + height]],
                        segments: strokes.clone(),
                    },
                    pos,
                )
            })
            .collect()
    }
}
