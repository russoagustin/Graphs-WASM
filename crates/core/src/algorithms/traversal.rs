//! Graph traversal algorithms (BFS, DFS).

use crate::algorithms::traits::{
    format_num, node_label, reconstruct_path, validate_params, Algorithm, AlgorithmError,
    AlgorithmMetadata, AlgorithmParams,
};
use crate::execution::{EdgeState, ExecutionEvent, ExecutionStep, ExecutionTrace, NodeState};
use crate::structures::graph::{EdgeId, Graph, NodeId};
use std::collections::{HashMap, HashSet, VecDeque};

/// Breadth-First Search (BFS) traversal and unweighted shortest-path finder.
#[derive(Debug, Default, Clone, Copy)]
pub struct Bfs;

impl Bfs {
    fn pseudocode_lines() -> Vec<String> {
        vec![
            "function BFS(G, start, target):".into(),
            "  queue ← [start]; visited ← {start}; dist[start] ← 0".into(),
            "  while queue is not empty:".into(),
            "    u ← queue.pop_front()".into(),
            "    if u == target: return reconstruct_path(u)".into(),
            "    for each neighbor v of u:".into(),
            "      if v not in visited:".into(),
            "        visited.add(v); parent[v] ← u; dist[v] ← dist[u] + 1".into(),
            "        queue.push_back(v)".into(),
        ]
    }
}

impl Algorithm for Bfs {
    fn metadata(&self) -> AlgorithmMetadata {
        AlgorithmMetadata {
            id: "bfs".into(),
            name: "Breadth-First Search (BFS)".into(),
            category: "traversal".into(),
            complexity: "O(V + E)".into(),
            description: "Explores the graph level by level using a FIFO queue. Finds the fewest-edge path in unweighted graphs.".into(),
            supports_target: true,
            allows_negative_weights: true,
            uses_weights: false,
            pseudocode: Self::pseudocode_lines(),
        }
    }

    fn run(
        &self,
        graph: &Graph,
        params: &AlgorithmParams,
    ) -> Result<ExecutionTrace, AlgorithmError> {
        validate_params(graph, params)?;
        let meta = self.metadata();
        let start = params.start;
        let target = params.target;

        let mut steps: Vec<ExecutionStep> = Vec::new();
        let mut queue: VecDeque<NodeId> = VecDeque::new();
        let mut visited: HashSet<NodeId> = HashSet::new();
        let mut parent_node: HashMap<NodeId, NodeId> = HashMap::new();
        let mut parent_edge: HashMap<NodeId, EdgeId> = HashMap::new();
        let mut dist: HashMap<NodeId, f64> = HashMap::new();
        let mut order: Vec<NodeId> = Vec::new();
        let mut found_target = false;

        // Initialize distance/parent table for all nodes sorted deterministically.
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

        visited.insert(start);
        dist.insert(start, 0.0);
        queue.push_back(start);

        init_events.push(ExecutionEvent::HighlightNode {
            node: start,
            state: NodeState::Queued,
        });
        init_events.push(ExecutionEvent::SetQueue {
            items: queue.iter().copied().collect(),
        });
        init_events.push(ExecutionEvent::SetOrder {
            items: order.clone(),
        });

        steps.push(ExecutionStep::new(
            steps.len(),
            format!(
                "Initialize BFS at node {} (dist = 0).",
                node_label(graph, start)
            ),
            Some(1),
            init_events,
        ));

        while let Some(u) = queue.pop_front() {
            order.push(u);
            let u_label = node_label(graph, u);

            let pop_events = vec![
                ExecutionEvent::HighlightNode {
                    node: u,
                    state: NodeState::Active,
                },
                ExecutionEvent::SetQueue {
                    items: queue.iter().copied().collect(),
                },
                ExecutionEvent::SetOrder {
                    items: order.clone(),
                },
            ];
            steps.push(ExecutionStep::new(
                steps.len(),
                format!("Dequeue node {} and visit it.", u_label),
                Some(3),
                pop_events,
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
                    let hops = dist.get(&u).copied().unwrap_or(0.0);
                    steps.push(ExecutionStep::new(
                        steps.len(),
                        format!(
                            "Target {} found in {} edge(s): {}.",
                            u_label,
                            format_num(hops),
                            path_labels.join(" → ")
                        ),
                        Some(4),
                        events,
                    ));
                }
                break;
            }

            let mut neighbors = graph.neighbors(u)?;
            neighbors.sort_by_key(|&(v, eid)| (v, eid));

            for (v, eid) in neighbors {
                let v_label = node_label(graph, v);
                if visited.contains(&v) {
                    steps.push(ExecutionStep::new(
                        steps.len(),
                        format!(
                            "Inspect edge {} → {}: {} already visited.",
                            u_label, v_label, v_label
                        ),
                        Some(6),
                        vec![ExecutionEvent::HighlightEdge {
                            edge: eid,
                            state: EdgeState::Visited,
                        }],
                    ));
                    continue;
                }

                visited.insert(v);
                parent_node.insert(v, u);
                parent_edge.insert(v, eid);
                let next_dist = dist.get(&u).copied().unwrap_or(0.0) + 1.0;
                dist.insert(v, next_dist);
                queue.push_back(v);

                steps.push(ExecutionStep::new(
                    steps.len(),
                    format!(
                        "Discover {} via {} (dist = {}), enqueue {}.",
                        v_label,
                        u_label,
                        format_num(next_dist),
                        v_label
                    ),
                    Some(8),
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
                            distance: Some(next_dist),
                        },
                        ExecutionEvent::SetParent {
                            node: v,
                            parent: Some(u),
                        },
                        ExecutionEvent::SetQueue {
                            items: queue.iter().copied().collect(),
                        },
                    ],
                ));
            }

            steps.push(ExecutionStep::new(
                steps.len(),
                format!("Finished exploring neighbors of {}.", u_label),
                Some(2),
                vec![ExecutionEvent::HighlightNode {
                    node: u,
                    state: NodeState::Visited,
                }],
            ));
        }

        let summary = if let Some(tgt) = target {
            let t_label = node_label(graph, tgt);
            if found_target {
                let hops = dist.get(&tgt).copied().unwrap_or(0.0);
                format!(
                    "BFS reached {t_label} from {} in {} edge(s).",
                    node_label(graph, start),
                    format_num(hops)
                )
            } else {
                steps.push(ExecutionStep::new(
                    steps.len(),
                    format!("BFS complete: target {t_label} is unreachable."),
                    Some(2),
                    Vec::new(),
                ));
                format!("Target {t_label} is unreachable from {}.", node_label(graph, start))
            }
        } else {
            let order_labels: Vec<String> = order.iter().map(|n| node_label(graph, *n)).collect();
            let msg = format!(
                "BFS complete. Visited {} node(s): {}.",
                order.len(),
                order_labels.join(" → ")
            );
            steps.push(ExecutionStep::new(steps.len(), msg.clone(), Some(2), Vec::new()));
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

/// Depth-First Search (DFS) traversal (iterative stack-based).
#[derive(Debug, Default, Clone, Copy)]
pub struct Dfs;

impl Dfs {
    fn pseudocode_lines() -> Vec<String> {
        vec![
            "function DFS(G, start, target):".into(),
            "  stack ← [start]; visited ← ∅".into(),
            "  while stack is not empty:".into(),
            "    u ← stack.pop()".into(),
            "    if u in visited: continue".into(),
            "    visited.add(u)".into(),
            "    if u == target: return reconstruct_path(u)".into(),
            "    for each neighbor v of u (reverse order):".into(),
            "      if v not in visited: parent[v] ← u; stack.push(v)".into(),
        ]
    }
}

impl Algorithm for Dfs {
    fn metadata(&self) -> AlgorithmMetadata {
        AlgorithmMetadata {
            id: "dfs".into(),
            name: "Depth-First Search (DFS)".into(),
            category: "traversal".into(),
            complexity: "O(V + E)".into(),
            description: "Explores as deep as possible along each branch using a LIFO stack before backtracking.".into(),
            supports_target: true,
            allows_negative_weights: true,
            uses_weights: false,
            pseudocode: Self::pseudocode_lines(),
        }
    }

    fn run(
        &self,
        graph: &Graph,
        params: &AlgorithmParams,
    ) -> Result<ExecutionTrace, AlgorithmError> {
        validate_params(graph, params)?;
        let meta = self.metadata();
        let start = params.start;
        let target = params.target;

        let mut steps: Vec<ExecutionStep> = Vec::new();
        let mut stack: Vec<NodeId> = vec![start];
        let mut visited: HashSet<NodeId> = HashSet::new();
        let mut parent_node: HashMap<NodeId, NodeId> = HashMap::new();
        let mut parent_edge: HashMap<NodeId, EdgeId> = HashMap::new();
        let mut order: Vec<NodeId> = Vec::new();
        let mut found_target = false;

        let mut all_nodes: Vec<NodeId> = graph.nodes().map(|n| n.id).collect();
        all_nodes.sort();
        let mut init_events: Vec<ExecutionEvent> = Vec::new();
        for nid in all_nodes {
            init_events.push(ExecutionEvent::SetParent {
                node: nid,
                parent: None,
            });
        }
        init_events.push(ExecutionEvent::HighlightNode {
            node: start,
            state: NodeState::Queued,
        });
        init_events.push(ExecutionEvent::SetStack {
            items: stack.clone(),
        });
        init_events.push(ExecutionEvent::SetOrder {
            items: order.clone(),
        });

        steps.push(ExecutionStep::new(
            steps.len(),
            format!("Initialize DFS stack with {}.", node_label(graph, start)),
            Some(1),
            init_events,
        ));

        while let Some(u) = stack.pop() {
            let u_label = node_label(graph, u);

            if visited.contains(&u) {
                steps.push(ExecutionStep::new(
                    steps.len(),
                    format!("Pop {}: already visited, skip.", u_label),
                    Some(4),
                    vec![ExecutionEvent::SetStack {
                        items: stack.clone(),
                    }],
                ));
                continue;
            }

            visited.insert(u);
            order.push(u);

            let mut visit_events = vec![
                ExecutionEvent::HighlightNode {
                    node: u,
                    state: NodeState::Active,
                },
                ExecutionEvent::SetStack {
                    items: stack.clone(),
                },
                ExecutionEvent::SetOrder {
                    items: order.clone(),
                },
            ];
            if let Some(&eid) = parent_edge.get(&u) {
                visit_events.push(ExecutionEvent::HighlightEdge {
                    edge: eid,
                    state: EdgeState::Active,
                });
            }

            steps.push(ExecutionStep::new(
                steps.len(),
                format!("Pop and visit node {}.", u_label),
                Some(5),
                visit_events,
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
                            "Target {} found via DFS path: {}.",
                            u_label,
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
            // Push in reverse so the smallest neighbor ID is popped first.
            neighbors.reverse();

            for (v, eid) in neighbors {
                let v_label = node_label(graph, v);
                if visited.contains(&v) {
                    continue;
                }
                parent_node.entry(v).or_insert(u);
                parent_edge.entry(v).or_insert(eid);
                stack.push(v);

                steps.push(ExecutionStep::new(
                    steps.len(),
                    format!("Push neighbor {} onto stack (from {}).", v_label, u_label),
                    Some(8),
                    vec![
                        ExecutionEvent::HighlightNode {
                            node: v,
                            state: NodeState::Queued,
                        },
                        ExecutionEvent::SetParent {
                            node: v,
                            parent: parent_node.get(&v).copied(),
                        },
                        ExecutionEvent::SetStack {
                            items: stack.clone(),
                        },
                    ],
                ));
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
                format!("Mark {} as explored.", u_label),
                Some(2),
                done_events,
            ));
        }

        let summary = if let Some(tgt) = target {
            let t_label = node_label(graph, tgt);
            if found_target {
                format!("DFS found target {t_label} from {}.", node_label(graph, start))
            } else {
                steps.push(ExecutionStep::new(
                    steps.len(),
                    format!("DFS complete: target {t_label} is unreachable."),
                    Some(2),
                    Vec::new(),
                ));
                format!("Target {t_label} is unreachable from {}.", node_label(graph, start))
            }
        } else {
            let order_labels: Vec<String> = order.iter().map(|n| node_label(graph, *n)).collect();
            let msg = format!(
                "DFS complete. Visited {} node(s): {}.",
                order.len(),
                order_labels.join(" → ")
            );
            steps.push(ExecutionStep::new(steps.len(), msg.clone(), Some(2), Vec::new()));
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
