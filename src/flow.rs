//! Layered layouts on a 100 by 70 canvas, with the origin at bottom left.

#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    /// Left, bottom, right, top in node order.
    pub boxes: Vec<[f64; 4]>,
    /// Boundary-to-boundary polylines in edge order.
    pub routes: Vec<Vec<[f64; 2]>>,
}

const HEIGHT: f64 = 8.0;
const MARGIN: f64 = 3.0;
const MIN_GAP: f64 = 5.0;
const ARROW_SPACE: f64 = 2.25;

/// Generate top-down and left-to-right candidates for a DAG with zero-based node IDs.
/// Widths include label padding. The caller chooses a layout and adds arrowheads.
pub fn layouts(widths: &[f64], edges: &[[usize; 2]]) -> Result<Vec<Layout>, String> {
    let n = widths.len();
    if n == 0 {
        return Err("flow needs at least one node".into());
    }
    for (i, w) in widths.iter().enumerate() {
        if !w.is_finite() || *w <= 0.0 {
            return Err(format!("node {i} needs a finite, positive width"));
        }
    }
    let mut parents = vec![Vec::new(); n];
    let mut children = vec![Vec::new(); n];
    for &[a, b] in edges {
        if a >= n || b >= n {
            return Err(format!("edge {a} -> {b} refers to a missing node"));
        }
        if children[a].contains(&b) {
            return Err(format!("duplicate edge {a} -> {b}"));
        }
        children[a].push(b);
        parents[b].push(a);
    }

    let mut degree: Vec<_> = parents.iter().map(Vec::len).collect();
    let mut ready: Vec<_> = (0..n).filter(|&i| degree[i] == 0).collect();
    let mut ranks = Vec::new();
    while !ready.is_empty() {
        let mut rank = std::mem::take(&mut ready);
        rank.sort_unstable();
        for &i in &rank {
            for &j in &children[i] {
                degree[j] -= 1;
                if degree[j] == 0 {
                    ready.push(j);
                }
            }
        }
        ranks.push(rank);
    }
    if degree.iter().any(|&d| d != 0) {
        return Err("flow contains a directed cycle".into());
    }

    let mut candidates = Vec::new();
    for neighbors in [None, Some(&parents), Some(&children)] {
        if let Some(adj) = neighbors {
            let mut pos = vec![0.0; n];
            for rank in &ranks {
                for (j, &i) in rank.iter().enumerate() {
                    pos[i] = (j as f64 + 0.5) / rank.len() as f64;
                }
            }
            for rank in &mut ranks {
                let mean = |i: usize| {
                    if adj[i].is_empty() {
                        pos[i]
                    } else {
                        adj[i].iter().map(|&j| pos[j]).sum::<f64>() / adj[i].len() as f64
                    }
                };
                rank.sort_by(|&a, &b| mean(a).total_cmp(&mean(b)));
            }
        }
        for down in [true, false] {
            if let Some(layout) = place(widths, edges, &ranks, down)
                && !candidates.contains(&layout)
            {
                candidates.push(layout);
            }
        }
    }
    if candidates.is_empty() {
        return Err("flow does not fit the 100 by 70 canvas with room for arrows".into());
    }
    Ok(candidates)
}

// Work in distance along the flow and distance across it until the final projection.
#[derive(Clone, Copy, Default)]
struct Node {
    start: f64,
    end: f64,
    middle: f64,
    span: f64,
    rank: usize,
}

fn place(widths: &[f64], edges: &[[usize; 2]], ranks: &[Vec<usize>], down: bool) -> Option<Layout> {
    let (length, breadth) = if down { (70.0, 100.0) } else { (100.0, 70.0) };
    let size = |i: usize| widths[i].max(HEIGHT);
    let span = |i| if down { size(i) } else { HEIGHT };
    let depths: Vec<_> = ranks
        .iter()
        .map(|rank| {
            if down {
                HEIGHT
            } else {
                rank.iter().copied().map(size).fold(0.0, f64::max)
            }
        })
        .collect();
    let slack = length - depths.iter().sum::<f64>();
    let intervals = (ranks.len() - 1) as f64;
    if slack < 2.0 * MARGIN + intervals * MIN_GAP {
        return None;
    }
    let gap = ((slack - 2.0 * MARGIN) / intervals.max(1.0)).min(18.0);
    let mut start = (slack - gap * intervals) / 2.0;
    let mut nodes = vec![Node::default(); widths.len()];
    for (r, rank) in ranks.iter().enumerate() {
        let free = breadth - rank.iter().copied().map(span).sum::<f64>();
        let spaces = (rank.len() - 1) as f64;
        if free < 2.0 * MARGIN + spaces * 4.0 {
            return None;
        }
        let padding = ((free - 2.0 * MARGIN) / spaces.max(1.0)).min(12.0);
        let mut offset = (free - spaces * padding) / 2.0;
        for &i in rank {
            nodes[i] = Node {
                start,
                end: start + depths[r],
                middle: offset + span(i) / 2.0,
                span: span(i),
                rank: r,
            };
            offset += span(i) + padding;
        }
        start += depths[r] + gap;
    }

    let point = |along, across| {
        if down {
            [across, 70.0 - along]
        } else {
            [along, 70.0 - across]
        }
    };
    let boxes = nodes
        .iter()
        .map(|node| {
            let [left, top] = point(node.start, node.middle - node.span / 2.0);
            let [right, bottom] = point(node.end, node.middle + node.span / 2.0);
            [left, bottom, right, top]
        })
        .collect();

    let outgoing = ports(&nodes, edges, 0);
    let incoming = ports(&nodes, edges, 1);
    let mut channels = vec![Vec::new(); ranks.len() - 1];
    let bypasses = edges
        .iter()
        .filter(|&&[a, b]| nodes[b].rank > nodes[a].rank + 1)
        .count();
    let mut lane = breadth - MARGIN;
    for (k, &[a, b]) in edges.iter().enumerate() {
        let (from, to) = (nodes[a].rank, nodes[b].rank);
        let (s, t) = (outgoing[k], incoming[k]);
        if to > from + 1 {
            lane += MARGIN / (bypasses + 1) as f64;
            channels[from].push((k, s, lane));
            channels[to - 1].push((k, lane, t));
        } else if (s - t).abs() > 1e-9 {
            channels[from].push((k, s, t));
        }
    }

    let mut routes: Vec<_> = edges
        .iter()
        .enumerate()
        .map(|(k, &[a, _])| vec![point(nodes[a].end, outgoing[k])])
        .collect();
    for (r, moves) in channels.iter_mut().enumerate() {
        // A path turning toward the outside of a fan must bend first.
        moves.sort_by(|&(_, s, t), &(_, u, v)| {
            let order = |s: f64, t: f64| if s < t { -s } else { s };
            order(s, t).total_cmp(&order(u, v))
        });
        let mut levels = vec![0; moves.len()];
        for (i, &(_, s, t)) in moves.iter().enumerate() {
            for (j, &(_, u, v)) in moves[..i].iter().enumerate() {
                if s.min(t) <= u.max(v) && u.min(v) <= s.max(t) {
                    levels[i] = levels[i].max(levels[j] + 1);
                }
            }
        }
        let last = levels.iter().copied().max().unwrap_or(0) as f64;
        let pitch = ((gap - 2.0 * ARROW_SPACE) / last.max(1.0)).min(2.0);
        for (&(k, s, t), level) in moves.iter().zip(levels) {
            let bend = nodes[ranks[r][0]].end + gap / 2.0 + (level as f64 - last / 2.0) * pitch;
            routes[k].extend([point(bend, s), point(bend, t)]);
        }
    }
    for (k, &[_, b]) in edges.iter().enumerate() {
        let port = if routes[k].len() == 1 {
            outgoing[k]
        } else {
            incoming[k]
        };
        routes[k].push(point(nodes[b].start, port));
    }
    Some(Layout { boxes, routes })
}

// Reserve distinct ports in the order of the opposite endpoints.
fn ports(nodes: &[Node], edges: &[[usize; 2]], side: usize) -> Vec<f64> {
    let mut incident = vec![Vec::new(); nodes.len()];
    for (k, edge) in edges.iter().enumerate() {
        incident[edge[side]].push(k);
    }
    let mut ports = vec![0.0; edges.len()];
    for (node, list) in nodes.iter().zip(incident.iter_mut()) {
        list.sort_by(|&a, &b| {
            let key = |k: usize| {
                let other = nodes[edges[k][1 - side]];
                if node.rank.abs_diff(other.rank) > 1 {
                    f64::INFINITY
                } else {
                    other.middle
                }
            };
            key(a).total_cmp(&key(b))
        });
        for (j, &k) in list.iter().enumerate() {
            ports[k] = node.middle + node.span * ((j + 1) as f64 / (list.len() + 1) as f64 - 0.5);
        }
    }
    ports
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boundary([x, y]: [f64; 2], [l, b, r, t]: [f64; 4]) -> bool {
        ((x == l || x == r) && y > b && y < t) || ((y == b || y == t) && x > l && x < r)
    }

    fn check(widths: &[f64], edges: &[[usize; 2]]) -> Vec<Layout> {
        let choices = layouts(widths, edges).unwrap();
        assert!(!choices.is_empty());
        assert_eq!(choices, layouts(widths, edges).unwrap());
        for layout in &choices {
            assert_eq!(layout.boxes.len(), widths.len());
            for (i, &[l, b, r, t]) in layout.boxes.iter().enumerate() {
                assert!(l >= 0.0 && r <= 100.0 && b >= 0.0 && t <= 70.0);
                assert!(r - l >= widths[i] - 1e-9 && t - b >= 7.0);
                for &[x, y, u, v] in &layout.boxes[..i] {
                    assert!(x > r || u < l || y > t || v < b);
                }
            }
            assert_eq!(layout.routes.len(), edges.len());
            for (path, &[a, b]) in layout.routes.iter().zip(edges) {
                assert!(boundary(path[0], layout.boxes[a]));
                let last = path.len() - 1;
                assert!(boundary(path[last], layout.boxes[b]));
                for segment in path.windows(2) {
                    let [x, y] = segment[0];
                    let [u, v] = segment[1];
                    assert!((x == u) ^ (y == v));
                    for &[left, bottom, right, top] in &layout.boxes {
                        assert!(
                            x.max(u) <= left
                                || x.min(u) >= right
                                || y.max(v) <= bottom
                                || y.min(v) >= top
                        );
                    }
                }
                let [x, y] = path[last];
                let [u, v] = path[last - 1];
                assert!((x - u).abs() + (y - v).abs() >= 2.0);
            }
        }
        choices
    }

    #[test]
    fn five_ranks_branch_and_rejoin_at_separate_ports() {
        let layouts = check(
            &[17.0, 20.0, 24.0, 14.0, 21.0, 19.0],
            &[[0, 1], [1, 2], [1, 3], [2, 4], [3, 4], [4, 5]],
        );
        for layout in layouts {
            let paths = layout.routes;
            assert_ne!(paths[1][0], paths[2][0]);
            assert_ne!(paths[3].last(), paths[4].last());
        }
    }

    #[test]
    fn offers_straight_routes_for_crossed_input_order() {
        let layouts = check(&[16.0; 4], &[[0, 3], [1, 2]]);
        assert!(
            layouts
                .iter()
                .any(|l| l.routes.iter().all(|p| p.len() == 2))
        );
        assert!(layouts.iter().any(|l| l.routes.iter().any(|p| p.len() > 2)));
    }

    #[test]
    fn skip_edge_clears_intermediate_node_even_in_shuffled_input() {
        check(&[16.0, 18.0, 20.0], &[[2, 0], [1, 0], [2, 1]]);
    }

    #[test]
    fn wide_rank_can_fit_as_a_column() {
        check(&[32.0; 4], &[[0, 1], [0, 2], [0, 3]]);
    }

    #[test]
    fn dense_fan_uses_disjoint_elbows() {
        for layout in check(&[14.0; 5], &[[0, 1], [0, 2], [0, 3], [0, 4]]) {
            let a = &layout.routes[0];
            let b = &layout.routes[1];
            assert!(a[1][0] != b[1][0] && a[1][1] != b[1][1]);
        }
    }

    #[test]
    fn rejects_invalid_or_oversized_flows() {
        assert!(layouts(&[], &[]).is_err());
        for w in [f64::NAN, f64::INFINITY, 0.0, -1.0, 101.0] {
            assert!(layouts(&[w], &[]).is_err());
        }
        let widths = &[16.0; 2];
        assert!(layouts(widths, &[[0, 1], [0, 1]]).is_err());
        assert!(layouts(widths, &[[2, 0]]).is_err());
        assert!(layouts(widths, &[[0, 2]]).is_err());
        assert!(layouts(widths, &[[0, 0]]).is_err());
        assert!(layouts(widths, &[[0, 1], [1, 0]]).is_err());
        assert!(layouts(&[25.0; 6], &[[0, 1], [1, 2], [2, 3], [3, 4], [4, 5]]).is_err());
    }

    #[test]
    fn all_forward_edge_sets_on_five_nodes() {
        let pairs: Vec<_> = (0..5)
            .flat_map(|i| ((i + 1)..5).map(move |j| [i, j]))
            .collect();
        for mask in 0..(1 << pairs.len()) {
            let edges: Vec<_> = pairs
                .iter()
                .enumerate()
                .filter(|(i, _)| mask & (1 << i) != 0)
                .map(|(_, &edge)| edge)
                .collect();
            check(&[10.0, 12.7, 8.0, 14.2, 16.0], &edges);
        }
    }
}
