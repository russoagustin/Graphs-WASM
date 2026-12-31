//! Shortest-path algorithms (Dijkstra; A*, Bellman-Ford, Floyd-Warshall in Phase 4).

use crate::algorithms::traits::{
    format_num, node_label, reconstruct_path, validate_params, Algorithm, AlgorithmError,
    AlgorithmMetadata, AlgorithmParams,
};
use crate::execution::{EdgeState, ExecutionEvent, ExecutionStep, ExecutionTrace, NodeState};
use crate::structures::graph::{EdgeId, Graph, NodeId};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

#[derive(Debug, Clone, Copy)]
struct HeapEntry {
    distance: f64,
    node: NodeId,
}

impl PartialEq for HeapEntry {
    fn eq(&self, other: &Self) -> bool {
        self.node == other.node && self.distance.total_cmp(&other.distance) == Ordering::Equal
    }
}

impl Eq for HeapEntry {}

impl Ord for HeapEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reverse order so `BinaryHeap` acts as a min-heap (smallest distance, then lowest ID).
        other
            .distance
            .total_cmp(&self.distance)
            .then_with(|| other.node.cmp(&self.node))
    }
}

impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Dijkstra's shortest-path algorithm for graphs with non-negative edge weights.
#[derive(Debug, Default, Clone, Copy)]
pub struct Dijkstra;

impl Dijkstra {
    fn pseudocode_lines() -> Vec<String> {
        vec![
            "function Dijkstra(G, start, target):".into(),
            "  for each v in V: dist[v] ← ∞; parent[v] ← nil".into(),
            "  dist[start] ← 0; pq.push((0, start))".into(),
            "  while pq is not empty:".into(),
            "    (d, u) ← pq.pop_min()".into(),
            "    if u already settled: continue".into(),
            "    if u == target: return reconstruct_path(u)".into(),
            "    for each edge (u, v, w):".into(),
            "      if dist[u] + w < dist[v]:".into(),
            "        dist[v] ← dist[u] + w; parent[v] ← u; pq.push((dist[v], v))".into(),
        ]
    }
}

impl Algorithm for Dijkstra {
    fn metadata(&self) -> AlgorithmMetadata {
        AlgorithmMetadata {
            id: "dijkstra".into(),
            name: "Dijkstra's Shortest Path".into(),
            category: "shortest_path".into(),
            complexity: "O((V + E) log V)".into(),
            description: "Computes minimum-weight paths from a start node using a greedy min-priority queue. Requires non-negative edge weights.".into(),
            supports_target: true,
            allows_negative_weights: false,
            uses_weights: true,
            pseudocode: Self::pseudocode_lines(),
        }
    }

    fn run(
        &self,
        graph: &Graph,
        params: &AlgorithmParams,
    ) -> Result<ExecutionTrace, AlgorithmError> {
        validate_params(graph, params)?;

        // Reject negative weights up front so traces are always mathematically sound.
        for edge in graph.edges() {
            if edge.weight < 0.0 {
                return Err(AlgorithmError::NegativeEdgeWeight {
                    edge: edge.id,
                    weight: edge.weight,
                });
            }
        }

        let meta = self.metadata();
        let start = params.start;
        let target = params.target;

        let mut steps: Vec<ExecutionStep> = Vec::new();
        let mut dist: HashMap<NodeId, f64> = HashMap::new();
        let mut parent_node: HashMap<NodeId, NodeId> = HashMap::new();
        let mut parent_edge: HashMap<NodeId, EdgeId> = HashMap::new();
        let mut settled: HashSet<NodeId> = HashSet::new();
        let mut order: Vec<NodeId> = Vec::new();
        let mut heap: BinaryHeap<HeapEntry> = BinaryHeap::new();
        let mut found_target = false;

        let mut all_nodes: Vec<NodeId> = graph.nodes().map(|n| n.id).collect();
        all_nodes.sort();
        let mut init_events: Vec<ExecutionEvent> = Vec::new();
        for nid in all_nodes {
            init_events.push(ExecutionEvent::SetDistance {
                node: nid,
                distance: if nid == start { Some(0.0) } else { None },
            });
            init_events.push(ExecutionEvent::SetParent {
                node: nid,
                parent: None,
            });
        }

        dist.insert(start, 0.0);
        heap.push(HeapEntry {
            distance: 0.0,
            node: start,
        });

        init_events.push(ExecutionEvent::HighlightNode {
            node: start,
            state: NodeState::Queued,
        });
        init_events.push(ExecutionEvent::SetQueue {
            items: sorted_heap_nodes(&heap),
        });
        init_events.push(ExecutionEvent::SetOrder {
            items: order.clone(),
        });

        steps.push(ExecutionStep::new(
            steps.len(),
            format!(
                "Initialize distances (∞) and push {} with dist = 0.",
                node_label(graph, start)
            ),
            Some(2),
            init_events,
        ));

        while let Some(HeapEntry {
            distance: d_u,
            node: u,
        }) = heap.pop()
        {
            if settled.contains(&u) {
                continue;
            }
            if let Some(&best) = dist.get(&u) {
                if d_u > best {
                    continue;
                }
            }

            settled.insert(u);
            order.push(u);
            let u_label = node_label(graph, u);

            let mut settle_events = vec![
                ExecutionEvent::HighlightNode {
                    node: u,
                    state: NodeState::Active,
                },
                ExecutionEvent::SetQueue {
                    items: sorted_heap_nodes(&heap),
                },
                ExecutionEvent::SetOrder {
                    items: order.clone(),
                },
            ];
            if let Some(&eid) = parent_edge.get(&u) {
                settle_events.push(ExecutionEvent::HighlightEdge {
                    edge: eid,
                    state: EdgeState::Active,
                });
            }

            steps.push(ExecutionStep::new(
                steps.len(),
                format!(
                    "Pop minimum node {} (dist = {}).",
                    u_label,
                    format_num(d_u)
                ),
                Some(4),
                settle_events,
            ));

            if target == Some(u) {
                found_target = true;
                let mut events = Vec::new();
                if let Some((path_nodes, path_edges)) =
                    reconstruct_path(start, u, &parent_node, &parent_edge)
                {
                    for e in &path_edges {
                        events.push(ExecutionEvent::HighlightEdge {
                            edge: *e,
                            state: EdgeState::Path,
                        });
                    }
                    for n in &path_nodes {
                        events.push(ExecutionEvent::HighlightNode {
                            node: *n,
                            state: NodeState::Path,
                        });
                    }
                    let path_labels: Vec<String> =
                        path_nodes.iter().map(|n| node_label(graph, *n)).collect();
                    steps.push(ExecutionStep::new(
                        steps.len(),
                        format!(
                            "Shortest path to {} found (cost = {}): {}.",
                            u_label,
                            format_num(d_u),
                            path_labels.join(" → ")
                        ),
                        Some(6),
                        events,
                    ));
                }
                break;
            }

            let mut neighbors = graph.neighbors(u)?;
            neighbors.sort_by_key(|&(v, eid)| (v, eid));

            for (v, eid) in neighbors {
                let Some(edge) = graph.edge(eid) else {
                    continue;
                };
                if settled.contains(&v) {
                    continue;
                }
                let v_label = node_label(graph, v);
                let candidate = d_u + edge.weight;
                let current_best = dist.get(&v).copied();
                let improves = current_best.is_none_or(|b| candidate < b);

                if improves {
                    dist.insert(v, candidate);
                    parent_node.insert(v, u);
                    parent_edge.insert(v, eid);
                    heap.push(HeapEntry {
                        distance: candidate,
                        node: v,
                    });

                    let prev_str = current_best.map_or_else(|| "∞".into(), format_num);
                    steps.push(ExecutionStep::new(
                        steps.len(),
                        format!(
                            "Relax {} → {} (w = {}): {} → {}.",
                            u_label,
                            v_label,
                            format_num(edge.weight),
                            prev_str,
                            format_num(candidate)
                        ),
                        Some(9),
                        vec![
                            ExecutionEvent::HighlightEdge {
                                edge: eid,
                                state: EdgeState::Active,
                            },
                            ExecutionEvent::HighlightNode {
                                node: v,
                                state: NodeState::Queued,
                            },
                            ExecutionEvent::SetDistance {
                                node: v,
                                distance: Some(candidate),
                            },
                            ExecutionEvent::SetParent {
                                node: v,
                                parent: Some(u),
                            },
                            ExecutionEvent::SetQueue {
                                items: sorted_heap_nodes(&heap),
                            },
                        ],
                    ));
                } else {
                    let best_str = current_best.map_or_else(|| "∞".into(), format_num);
                    steps.push(ExecutionStep::new(
                        steps.len(),
                        format!(
                            "Check {} → {} (w = {}): candidate {} ≥ current {}.",
                            u_label,
                            v_label,
                            format_num(edge.weight),
                            format_num(candidate),
                            best_str
                        ),
                        Some(8),
                        vec![ExecutionEvent::HighlightEdge {
                            edge: eid,
                            state: EdgeState::Visited,
                        }],
                    ));
                }
            }

            let mut done_events = vec![ExecutionEvent::HighlightNode {
                node: u,
                state: NodeState::Visited,
            }];
            if let Some(&eid) = parent_edge.get(&u) {
                done_events.push(ExecutionEvent::HighlightEdge {
                    edge: eid,
                    state: EdgeState::Visited,
                });
            }
            steps.push(ExecutionStep::new(
                steps.len(),
                format!("Settle node {} (final dist = {}).", u_label, format_num(d_u)),
                Some(3),
                done_events,
            ));
        }

        let summary = if let Some(tgt) = target {
            let t_label = node_label(graph, tgt);
            if found_target {
                let cost = dist.get(&tgt).copied().unwrap_or(0.0);
                format!(
                    "Dijkstra shortest cost from {} to {t_label} is {}.",
                    node_label(graph, start),
                    format_num(cost)
                )
            } else {
                steps.push(ExecutionStep::new(
                    steps.len(),
                    format!("Dijkstra complete: target {t_label} is unreachable."),
                    Some(3),
                    Vec::new(),
                ));
                format!(
                    "Target {t_label} is unreachable from {}.",
                    node_label(graph, start)
                )
            }
        } else {
            let msg = format!(
                "Dijkstra complete. Settled {} reachable node(s) from {}.",
                order.len(),
                node_label(graph, start)
            );
            steps.push(ExecutionStep::new(steps.len(), msg.clone(), Some(3), Vec::new()));
            msg
        };

        Ok(ExecutionTrace {
            algorithm_id: meta.id,
            algorithm_name: meta.name,
            category: meta.category,
            complexity: meta.complexity,
            start_node: start,
            target_node: target,
            pseudocode: meta.pseudocode,
            steps,
            summary,
        })
    }
}

fn sorted_heap_nodes(heap: &BinaryHeap<HeapEntry>) -> Vec<NodeId> {
    let mut entries: Vec<HeapEntry> = heap.iter().copied().collect();
    entries.sort_by(|a, b| {
        a.distance
            .total_cmp(&b.distance)
            .then_with(|| a.node.cmp(&b.node))
    });
    entries.into_iter().map(|e| e.node).collect()
}
