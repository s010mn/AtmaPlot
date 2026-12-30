use crate::{Geometry, flow};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{collections::HashMap, fmt::Write};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flow {
    nodes: Vec<Node>,
    edges: Vec<[String; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Node {
    id: String,
    label: String,
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

impl Flow {
    pub fn candidates(&self) -> Result<Vec<(Geometry, String)>> {
        let mut widths = Vec::new();
        let mut names = HashMap::new();
        let mut han = 0;
        for (index, n) in self.nodes.iter().enumerate() {
            ensure!(
                !n.id.trim().is_empty() && names.insert(&n.id, index).is_none(),
                "expected unique nonempty node IDs"
            );
            ensure!(
                !n.label.trim().is_empty() && !n.label.chars().any(char::is_control),
                "node labels must be single-line text"
            );
            han += n
                .label
                .chars()
                .filter(|c| ('\u{3400}'..='\u{9fff}').contains(c))
                .count();
            let advance = n
                .label
                .chars()
                .map(|c| if c.is_ascii() { 1.55 } else { 2.35 })
                .sum::<f64>();
            widths.push((advance + 7.0).max(15.));
        }
        ensure!(han <= 120, "flow exceeds 120 Chinese characters");
        let lookup = |id: &String| {
            names
                .get(id)
                .copied()
                .with_context(|| format!("unknown node {id}"))
        };
        let edges = self
            .edges
            .iter()
            .map(|[a, b]| Ok([lookup(a)?, lookup(b)?]))
            .collect::<Result<Vec<_>>>()?;
        let layouts = flow::layouts(&widths, &edges).map_err(anyhow::Error::msg)?;
        Ok(layouts
            .into_iter()
            .map(|layout| {
                let source = document(&self.nodes, &edges, &layout);
                let segments = layout
                    .routes
                    .iter()
                    .flat_map(|path| path.windows(2))
                    .map(|w| [w[0][0], w[0][1], w[1][0], w[1][1]])
                    .collect();
                (
                    Geometry {
                        boxes: layout.boxes,
                        segments,
                    },
                    source,
                )
            })
            .collect())
    }
}

fn port([x, y]: [f64; 2], [l, b, r, t]: [f64; 4]) -> (f64, f64) {
    ((x - l) / (r - l), (t - y) / (t - b))
}

fn document(nodes: &[Node], edges: &[[usize; 2]], layout: &flow::Layout) -> String {
    let mut xml = String::from(
        r##"<mxfile>
<diagram id="flow" name="Flow">
<mxGraphModel grid="1" gridSize="10" page="1" pageWidth="1000" pageHeight="700" background="#FFFFFF">
<root>
<mxCell id="0"/>
<mxCell id="1" parent="0"/>
"##,
    );
    for (i, (node, &[l, b, r, t])) in nodes.iter().zip(&layout.boxes).enumerate() {
        writeln!(xml, r#"<mxCell id="n{i}" value="{}" vertex="1" parent="1" style="rounded=0;html=0;align=center;verticalAlign=middle;fontFamily=SimSun;fontSize=23;fontColor=#000000;strokeColor=#000000;strokeWidth=1.7;fillColor=#FFFFFF;">
<mxGeometry x="{:.3}" y="{:.3}" width="{:.3}" height="{:.3}" as="geometry"/>
</mxCell>"#,escape(&node.label),l*10.,(70.-t)*10.,(r-l)*10.,(t-b)*10.).unwrap();
    }
    for (i, (&[a, b], route)) in edges.iter().zip(&layout.routes).enumerate() {
        let (sx, sy) = port(route[0], layout.boxes[a]);
        let (tx, ty) = port(*route.last().unwrap(), layout.boxes[b]);
        writeln!(xml,r#"<mxCell id="e{i}" edge="1" source="n{a}" target="n{b}" parent="1" style="edgeStyle=none;rounded=0;html=0;strokeWidth=1.7;strokeColor=#000000;endArrow=block;endFill=1;endSize=9;exitX={sx:.6};exitY={sy:.6};exitPerimeter=0;entryX={tx:.6};entryY={ty:.6};entryPerimeter=0;">
<mxGeometry relative="1" as="geometry">"#).unwrap();
        if route.len() > 2 {
            xml.push_str("<Array as=\"points\">\n");
            for &[x, y] in &route[1..route.len() - 1] {
                writeln!(
                    xml,
                    r#"<mxPoint x="{:.3}" y="{:.3}"/>"#,
                    x * 10.,
                    (70. - y) * 10.
                )
                .unwrap();
            }
            xml.push_str("</Array>\n");
        }
        xml.push_str("</mxGeometry>\n</mxCell>\n");
    }
    xml.push_str("</root>\n</mxGraphModel>\n</diagram>\n</mxfile>\n");
    xml
}
