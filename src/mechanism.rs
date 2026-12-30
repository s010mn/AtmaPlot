use crate::Geometry;
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::fmt::Write;

type Point = [f64; 2];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mechanism {
    elements: Vec<Element>,
    labels: Vec<Label>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
enum Element {
    Ellipse {
        center: Point,
        radii: Point,
        #[serde(default)]
        style: Style,
    },
    Path {
        points: Vec<Point>,
        #[serde(default)]
        style: Style,
        #[serde(default)]
        arrows: Arrows,
    },
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "lowercase")]
enum Style {
    #[default]
    Solid,
    Dashed,
    Guide,
    Filled,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "lowercase")]
enum Arrows {
    #[default]
    None,
    End,
    Both,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Label {
    text: String,
    positions: Vec<Point>,
}

const PREAMBLE: &str = r"\documentclass[tikz,border=0pt]{standalone}
\usepackage{xeCJK}
\usetikzlibrary{arrows.meta}
\IfFontExistsTF{Times New Roman}{\setmainfont{Times New Roman}}{\setmainfont{TeX Gyre Termes}}
\IfFontExistsTF{SimSun}{\setCJKmainfont{SimSun}}{\setCJKmainfont{FandolSong-Regular.otf}}
\begin{document}
\begin{tikzpicture}[
  x=1.4mm, y=1.4mm, line join=round, >=Latex,
  contour/.style={line width=.85pt},
  reference/.style={black!65, line width=.65pt, dash pattern=on 3pt off 2pt},
  guide/.style={black!60, line width=.45pt},
  shaded contour/.style={contour, fill=black!9},
  every node/.style={inner sep=0pt, font=\fontsize{10.5pt}{13pt}\selectfont}
]
\useasboundingbox (0,0) rectangle (100,70);
\begin{pgfinterruptboundingbox}
";

impl Mechanism {
    pub fn candidates(&self) -> Result<Vec<(Geometry, String)>> {
        ensure!(!self.elements.is_empty(), "expected at least one element");
        ensure!(self.labels.len() <= 120, "at most 120 labels");
        let mut drawing = PREAMBLE.to_owned();
        let mut geometry = Geometry::default();
        for (i, element) in self.elements.iter().enumerate() {
            element
                .draw(&mut drawing, &mut geometry)
                .with_context(|| format!("element {i}"))?;
            ensure!(geometry.segments.len() <= 10_000, "at most 10000 segments");
        }

        let mut count = 1;
        for label in &self.labels {
            ensure!(!label.positions.is_empty(), "each label needs a position");
            ensure!(label.positions.len() <= 32 / count, "at most 32 layouts");
            count *= label.positions.len();
        }

        let mut layouts = vec![(geometry, drawing); count];
        let mut stride = count;
        for (i, label) in self.labels.iter().enumerate() {
            let text = label.escaped().with_context(|| format!("label {i}"))?;
            stride /= label.positions.len();
            for (k, (g, tex)) in layouts.iter_mut().enumerate() {
                let [x, y] = label.positions[k / stride % label.positions.len()];
                let bounds = label.bounds([x, y]);
                ensure!(
                    inside([bounds[0], bounds[1]]) && inside([bounds[2], bounds[3]]),
                    "label {i} extends outside the canvas"
                );
                g.boxes.push(bounds);
                writeln!(tex, r"\node at ({x:.4},{y:.4}) {{{text}}};")?;
            }
        }
        for (_, tex) in &mut layouts {
            tex.push_str("\\end{pgfinterruptboundingbox}\n\\end{tikzpicture}\n\\end{document}\n");
        }
        Ok(layouts)
    }
}

fn inside([x, y]: Point) -> bool {
    (0.0..=100.0).contains(&x) && (0.0..=70.0).contains(&y)
}

impl Style {
    fn tikz(&self) -> &'static str {
        match self {
            Self::Solid => "contour",
            Self::Dashed => "reference",
            Self::Guide => "guide",
            Self::Filled => "shaded contour",
        }
    }
}

impl Element {
    fn draw(&self, tex: &mut String, g: &mut Geometry) -> Result<()> {
        match self {
            Self::Ellipse {
                center: [x, y],
                radii: [rx, ry],
                style,
            } => {
                ensure!(*rx >= 0.01 && *ry >= 0.01, "radii must be at least 0.01");
                ensure!(
                    inside([x - rx, y - ry]) && inside([x + rx, y + ry]),
                    "ellipse outside canvas"
                );
                writeln!(
                    tex,
                    r"\draw[{}] ({x:.4},{y:.4}) ellipse ({rx:.4} and {ry:.4});",
                    style.tikz()
                )?;
                let (mut a, mut b) = (x + rx, *y);
                for i in 1..=96 {
                    let (sin, cos) = (std::f64::consts::TAU * i as f64 / 96.0).sin_cos();
                    let (c, d) = (x + rx * cos, y + ry * sin);
                    g.segments.push([a, b, c, d]);
                    (a, b) = (c, d);
                }
            }
            Self::Path {
                points,
                style,
                arrows,
            } => {
                ensure!(
                    !matches!(style, Style::Filled),
                    "only ellipses support filled"
                );
                ensure!(
                    (2..=10_001).contains(&points.len()),
                    "expected 2 to 10001 points"
                );
                ensure!(points.iter().copied().all(inside), "path outside canvas");
                let tips = match arrows {
                    Arrows::None => "",
                    Arrows::End => ",->",
                    Arrows::Both => ",<->",
                };
                let [x, y] = points[0];
                write!(tex, r"\draw[{}{tips}] ({x:.4},{y:.4})", style.tikz())?;
                for (i, pair) in points.windows(2).enumerate() {
                    let [a, b] = pair[0];
                    let [c, d] = pair[1];
                    ensure!(
                        (a - c).hypot(b - d) >= 0.01,
                        "segment length must be at least 0.01"
                    );
                    g.segments.push([a, b, c, d]);
                    if i % 4 == 3 {
                        tex.push_str("\n  ");
                    }
                    write!(tex, " -- ({c:.4},{d:.4})")?;
                }
                tex.push_str(";\n");
            }
        }
        Ok(())
    }
}

impl Label {
    fn bounds(&self, [x, y]: Point) -> [f64; 4] {
        const EM: f64 = 10.5 * 25.4 / 72.27 / 1.4;
        const CLEARANCE: f64 = 0.55;
        let width_em: f64 = self
            .text
            .chars()
            .map(|c| match c {
                'm' | 'w' => 0.83,
                'a'..='z' | '0'..='9' | ' ' | '(' | ')' => 0.625,
                _ => 1.0,
            })
            .sum();
        let half_width = width_em * EM / 2.0 + CLEARANCE;
        let half_height = EM / 2.0 + CLEARANCE;
        [
            x - half_width,
            y - half_height,
            x + half_width,
            y + half_height,
        ]
    }

    fn escaped(&self) -> Result<String> {
        ensure!(
            !self.text.trim().is_empty()
                && !self.text.chars().any(char::is_control)
                && !self.text.contains(['\u{2028}', '\u{2029}']),
            "expected nonempty single-line text"
        );
        ensure!(self.text.chars().count() <= 60, "at most 60 characters");
        let mut out = String::new();
        for c in self.text.chars() {
            match c {
                '\\' => out.push_str(r"\textbackslash{}"),
                '^' => out.push_str(r"\textasciicircum{}"),
                '~' => out.push_str(r"\textasciitilde{}"),
                '{' | '}' | '#' | '$' | '%' | '&' | '_' => {
                    out.push('\\');
                    out.push(c);
                }
                _ => out.push(c),
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn labels_cannot_supply_tex_commands_or_caret_escapes() {
        let figure: Mechanism = serde_json::from_value(json!({
            "elements": [{"type":"ellipse", "center":[50,35], "radii":[5,8]}],
            "labels": [{"text":r"\input{x} ^^5c % # $ _ & ~", "positions":[[50,55]]}]
        }))
        .unwrap();
        let layouts = figure.candidates().unwrap();
        let tex = &layouts[0].1;
        assert!(!tex.contains(r"\input") && !tex.contains("^^"));
        assert!(tex.contains(r"\textbackslash{}input\{x\}"));
        assert!(tex.contains(r"\% \# \$ \_ \& \textasciitilde{}"));
    }

    #[test]
    fn rejects_unknown_fields_invalid_points_and_excessive_layouts() {
        let mut spec = json!({
            "elements": [{"type":"path", "points":[[0,0],[4,8]]}],
            "labels": [{"text":"A", "positions":vec![[50,35];6]},
                       {"text":"B", "positions":vec![[50,45];6]}]
        });
        let render = |v| serde_json::from_value::<Mechanism>(v)?.candidates();
        assert!(render(spec.clone()).is_err());
        spec["labels"][1]["positions"] = json!([[50, 45]]);
        assert_eq!(render(spec.clone()).unwrap().len(), 6);
        spec["elements"][0]["raw"] = json!("unsupported");
        assert!(render(spec.clone()).is_err());
        spec["elements"][0] = json!({"type":"path", "points":[[0,0],[4,71]]});
        assert!(render(spec).is_err());
    }
}
