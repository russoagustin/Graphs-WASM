//! Pointer-to-element hit testing and shared edge geometry helpers.
//!
//! Geometry calculations live here so `canvas.rs` and hit-testing always agree on
//! where nodes, curved parallel edges, and self-loops are located.

use graph_studio_core::structures::graph::{Edge, EdgeId, Graph, NodeId};
use std::collections::HashMap;

/// Default node radius in world units.
pub const DEFAULT_NODE_RADIUS: f64 = 24.0;
/// Screen-space tolerance (in CSS pixels) when clicking near an edge.
pub const EDGE_HIT_TOLERANCE_SCREEN_PX: f64 = 8.0;
/// Spacing between parallel edges in world units.
pub const PARALLEL_EDGE_SPACING: f64 = 38.0;
/// Radius of a rendered self-loop circle in world units.
pub const SELF_LOOP_RADIUS: f64 = 20.0;

/// Result of hit-testing a world-space point against the graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitTarget {
    Node(NodeId),
    Edge(EdgeId),
    None,
}

/// Precomputed curve layout for a single edge.
#[derive(Debug, Clone, Copy)]
pub struct EdgeGeometry {
    pub start_x: f64,
    pub start_y: f64,
    pub control_x: f64,
    pub control_y: f64,
    pub end_x: f64,
    pub end_y: f64,
    pub label_x: f64,
    pub label_y: f64,
    pub is_self_loop: bool,
    pub loop_center_x: f64,
    pub loop_center_y: f64,
    pub loop_radius: f64,
}

/// Computes a signed perpendicular offset for each edge so parallel and opposing edges never overlap.
pub fn compute_edge_offsets(graph: &Graph) -> HashMap<EdgeId, f64> {
    let mut groups: HashMap<(NodeId, NodeId), Vec<EdgeId>> = HashMap::new();
    for edge in graph.edges() {
        let key = if edge.source <= edge.target {
            (edge.source, edge.target)
        } else {
            (edge.target, edge.source)
        };
        groups.entry(key).or_default().push(edge.id);
    }

    let mut offsets = HashMap::with_capacity(graph.edge_count());
    for ((a, b), mut edge_ids) in groups {
        edge_ids.sort();
        if a == b {
            // Self-loops expand outward in stacked rings.
            for (index, edge_id) in edge_ids.into_iter().enumerate() {
                offsets.insert(edge_id, index as f64);
            }
            continue;
        }

        let count = edge_ids.len();
        if count == 1 {
            offsets.insert(edge_ids[0], 0.0);
            continue;
        }

        let mid = (count as f64 - 1.0) * 0.5;
        for (index, edge_id) in edge_ids.into_iter().enumerate() {
            let signed = (index as f64 - mid) * PARALLEL_EDGE_SPACING;
            offsets.insert(edge_id, signed);
        }
    }

    offsets
}

/// Computes geometry for a specific edge given its precomputed offset.
pub fn compute_edge_geometry(
    graph: &Graph,
    edge: &Edge,
    offset: f64,
    node_radius: f64,
) -> Option<EdgeGeometry> {
    let src = graph.node(edge.source)?;
    let dst = graph.node(edge.target)?;

    if edge.source == edge.target {
        let loop_radius = SELF_LOOP_RADIUS + offset * 14.0;
        let loop_center_x = src.x;
        let loop_center_y = src.y - node_radius - loop_radius * 0.55;
        return Some(EdgeGeometry {
            start_x: src.x,
            start_y: src.y,
            control_x: loop_center_x,
            control_y: loop_center_y - loop_radius,
            end_x: src.x,
            end_y: src.y,
            label_x: loop_center_x,
            label_y: loop_center_y - loop_radius - 6.0,
            is_self_loop: true,
            loop_center_x,
            loop_center_y,
            loop_radius,
        });
    }

    // Use a canonical node order for the perpendicular normal so opposing edges curve apart cleanly.
    let (nx, ny) = canonical_normal(edge.source, src.x, src.y, edge.target, dst.x, dst.y);
    let mid_x = (src.x + dst.x) * 0.5;
    let mid_y = (src.y + dst.y) * 0.5;
    let control_x = mid_x + nx * offset;
    let control_y = mid_y + ny * offset;

    // Quadratic Bézier midpoint at t = 0.5.
    let label_x = 0.25 * src.x + 0.5 * control_x + 0.25 * dst.x;
    let label_y = 0.25 * src.y + 0.5 * control_y + 0.25 * dst.y;

    Some(EdgeGeometry {
        start_x: src.x,
        start_y: src.y,
        control_x,
        control_y,
        end_x: dst.x,
        end_y: dst.y,
        label_x,
        label_y,
        is_self_loop: false,
        loop_center_x: 0.0,
        loop_center_y: 0.0,
        loop_radius: 0.0,
    })
}

/// Returns the topmost node containing world point `(wx, wy)`.
pub fn hit_test_node(graph: &Graph, wx: f64, wy: f64, node_radius: f64) -> Option<NodeId> {
    let radius_sq = node_radius * node_radius;
    graph
        .nodes()
        .filter(|node| {
            let dx = wx - node.x;
            let dy = wy - node.y;
            dx * dx + dy * dy <= radius_sq
        })
        .max_by_key(|node| node.id)
        .map(|node| node.id)
}

/// Returns the closest edge within screen-space tolerance of world point `(wx, wy)`.
pub fn hit_test_edge(
    graph: &Graph,
    wx: f64,
    wy: f64,
    zoom: f64,
    node_radius: f64,
) -> Option<EdgeId> {
    let safe_zoom = zoom.max(0.05);
    let tolerance = EDGE_HIT_TOLERANCE_SCREEN_PX / safe_zoom;
    let offsets = compute_edge_offsets(graph);

    let mut best: Option<(EdgeId, f64)> = None;
    for edge in graph.edges() {
        let offset = offsets.get(&edge.id).copied().unwrap_or(0.0);
        let Some(geom) = compute_edge_geometry(graph, edge, offset, node_radius) else {
            continue;
        };

        let dist = if geom.is_self_loop {
            let d_center =
                ((wx - geom.loop_center_x).powi(2) + (wy - geom.loop_center_y).powi(2)).sqrt();
            (d_center - geom.loop_radius).abs()
        } else if offset.abs() < 1e-6 {
            point_to_segment_distance(wx, wy, geom.start_x, geom.start_y, geom.end_x, geom.end_y)
        } else {
            point_to_quadratic_distance(
                wx,
                wy,
                geom.start_x,
                geom.start_y,
                geom.control_x,
                geom.control_y,
                geom.end_x,
                geom.end_y,
            )
        };

        if dist <= tolerance {
            match best {
                None => best = Some((edge.id, dist)),
                Some((best_id, best_dist))
                    if dist < best_dist
                        || ((dist - best_dist).abs() < 1e-6 && edge.id > best_id) =>
                {
                    best = Some((edge.id, dist));
                }
                _ => {}
            }
        }
    }

    best.map(|(id, _)| id)
}

/// Performs combined hit-testing giving nodes priority over edges.
pub fn hit_test(graph: &Graph, wx: f64, wy: f64, zoom: f64, node_radius: f64) -> HitTarget {
    if let Some(node_id) = hit_test_node(graph, wx, wy, node_radius) {
        return HitTarget::Node(node_id);
    }
    if let Some(edge_id) = hit_test_edge(graph, wx, wy, zoom, node_radius) {
        return HitTarget::Edge(edge_id);
    }
    HitTarget::None
}

fn canonical_normal(a: NodeId, ax: f64, ay: f64, b: NodeId, bx: f64, by: f64) -> (f64, f64) {
    let (dx, dy) = if a <= b {
        (bx - ax, by - ay)
    } else {
        (ax - bx, ay - by)
    };
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-6 {
        (0.0, -1.0)
    } else {
        (-dy / len, dx / len)
    }
}

fn point_to_segment_distance(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len_sq = dx * dx + dy * dy;
    if len_sq < 1e-9 {
        return ((px - x1).powi(2) + (py - y1).powi(2)).sqrt();
    }
    let t = (((px - x1) * dx + (py - y1) * dy) / len_sq).clamp(0.0, 1.0);
    let proj_x = x1 + t * dx;
    let proj_y = y1 + t * dy;
    ((px - proj_x).powi(2) + (py - proj_y).powi(2)).sqrt()
}

fn point_to_quadratic_distance(
    px: f64,
    py: f64,
    x0: f64,
    y0: f64,
    cx: f64,
    cy: f64,
    x1: f64,
    y1: f64,
) -> f64 {
    const SAMPLES: usize = 20;
    let mut min_dist = f64::INFINITY;
    let mut prev_x = x0;
    let mut prev_y = y0;

    for i in 1..=SAMPLES {
        let t = i as f64 / SAMPLES as f64;
        let inv = 1.0 - t;
        let qx = inv * inv * x0 + 2.0 * inv * t * cx + t * t * x1;
        let qy = inv * inv * y0 + 2.0 * inv * t * cy + t * t * y1;
        min_dist = min_dist.min(point_to_segment_distance(px, py, prev_x, prev_y, qx, qy));
        prev_x = qx;
        prev_y = qy;
    }

    min_dist
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_hit_test_prefers_highest_id_when_overlapping() {
        let mut graph = Graph::new(false);
        let a = graph.add_node("A", 0.0, 0.0);
        let b = graph.add_node("B", 10.0, 0.0);

        assert_eq!(
            hit_test_node(&graph, 5.0, 0.0, DEFAULT_NODE_RADIUS),
            Some(b)
        );
        assert_eq!(
            hit_test_node(&graph, -18.0, 0.0, DEFAULT_NODE_RADIUS),
            Some(a)
        );
        assert_eq!(hit_test_node(&graph, 100.0, 0.0, DEFAULT_NODE_RADIUS), None);
    }

    #[test]
    fn edge_hit_test_finds_straight_and_parallel_edges() {
        let mut graph = Graph::new(true);
        let a = graph.add_node("A", 0.0, 0.0);
        let b = graph.add_node("B", 200.0, 0.0);
        let e1 = graph.add_edge(a, b, 1.0).unwrap();
        let e2 = graph.add_edge(b, a, 2.0).unwrap();

        // Offsets are symmetric around y = 0; midpoint control offsets are +/-19, curve midpoints +/-9.5.
        assert_eq!(
            hit_test_edge(&graph, 100.0, -9.5, 1.0, DEFAULT_NODE_RADIUS),
            Some(e1)
        );
        assert_eq!(
            hit_test_edge(&graph, 100.0, 9.5, 1.0, DEFAULT_NODE_RADIUS),
            Some(e2)
        );
        assert_eq!(
            hit_test_edge(&graph, 100.0, 60.0, 1.0, DEFAULT_NODE_RADIUS),
            None
        );
    }

    #[test]
    fn self_loop_hit_test() {
        let mut graph = Graph::new(true);
        let a = graph.add_node("A", 0.0, 0.0);
        let e = graph.add_edge(a, a, 5.0).unwrap();
        let offsets = compute_edge_offsets(&graph);
        let geom = compute_edge_geometry(
            &graph,
            graph.edge(e).unwrap(),
            offsets[&e],
            DEFAULT_NODE_RADIUS,
        )
        .unwrap();

        assert!(geom.is_self_loop);
        let top_y = geom.loop_center_y - geom.loop_radius;
        assert_eq!(
            hit_test_edge(&graph, 0.0, top_y, 1.0, DEFAULT_NODE_RADIUS),
            Some(e)
        );
    }
}
