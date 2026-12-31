//! Common traits and contracts for visualizable algorithms.

use crate::algorithms::shortest_path::Dijkstra;
use crate::algorithms::traversal::{Bfs, Dfs};
use crate::execution::ExecutionTrace;
use crate::structures::graph::{EdgeId, Graph, GraphError, NodeId};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

/// Metadata describing an executable algorithm for UI discovery and inspection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlgorithmMetadata {
    pub id: String,
    pub name: String,
    pub category: String,
    pub complexity: String,
    pub description: String,
    pub supports_target: bool,
    pub allows_negative_weights: bool,
    pub uses_weights: bool,
    pub pseudocode: Vec<String>,
}

/// Parameters supplied when running an algorithm on a graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlgorithmParams {
    pub start: NodeId,
    pub target: Option<NodeId>,
}

/// Errors produced when validating or running an algorithm.
#[derive(Debug, Clone, PartialEq)]
pub enum AlgorithmError {
    Graph(GraphError),
    EmptyGraph,
    UnknownAlgorithm(String),
    NegativeEdgeWeight { edge: EdgeId, weight: f64 },
}

impl fmt::Display for AlgorithmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Graph(err) => write!(f, "{err}"),
            Self::EmptyGraph => write!(f, "cannot run algorithm on an empty graph"),
            Self::UnknownAlgorithm(id) => write!(f, "unknown algorithm '{id}'"),
            Self::NegativeEdgeWeight { edge, weight } => write!(
                f,
                "algorithm does not support negative edge weight {weight} on edge {edge}"
            ),
        }
    }
}

impl std::error::Error for AlgorithmError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Graph(err) => Some(err),
            Self::EmptyGraph | Self::UnknownAlgorithm(_) | Self::NegativeEdgeWeight { .. } => None,
        }
    }
}

impl From<GraphError> for AlgorithmError {
    fn from(err: GraphError) -> Self {
        Self::Graph(err)
    }
}

/// Contract implemented by every visualizable graph algorithm.
pub trait Algorithm {
    /// Returns static descriptor metadata (name, complexity, pseudocode, etc.).
    fn metadata(&self) -> AlgorithmMetadata;

    /// Executes the algorithm on `graph` and records a deterministic step-by-step trace.
    fn run(
        &self,
        graph: &Graph,
        params: &AlgorithmParams,
    ) -> Result<ExecutionTrace, AlgorithmError>;
}

/// Returns metadata for all algorithms registered in Phase 3.
pub fn catalog() -> Vec<AlgorithmMetadata> {
    vec![Bfs.metadata(), Dfs.metadata(), Dijkstra.metadata()]
}

/// Dispatches execution by algorithm ID (`"bfs"`, `"dfs"`, `"dijkstra"`).
pub fn run_algorithm(
    id: &str,
    graph: &Graph,
    params: &AlgorithmParams,
) -> Result<ExecutionTrace, AlgorithmError> {
    let normalized = id.trim().to_ascii_lowercase();
    match normalized.as_str() {
        "bfs" => Bfs.run(graph, params),
        "dfs" => Dfs.run(graph, params),
        "dijkstra" => Dijkstra.run(graph, params),
        _ => Err(AlgorithmError::UnknownAlgorithm(id.to_string())),
    }
}

/// Helper to reconstruct `(nodes, edges)` path from `start` to `target` using parent maps.
pub(crate) fn reconstruct_path(
    start: NodeId,
    target: NodeId,
    parent_node: &HashMap<NodeId, NodeId>,
    parent_edge: &HashMap<NodeId, EdgeId>,
) -> Option<(Vec<NodeId>, Vec<EdgeId>)> {
    let mut nodes = vec![target];
    let mut edges = Vec::new();
    let mut current = target;

    while current != start {
        let &prev = parent_node.get(&current)?;
        let &edge = parent_edge.get(&current)?;
        nodes.push(prev);
        edges.push(edge);
        current = prev;
    }

    nodes.reverse();
    edges.reverse();
    Some((nodes, edges))
}

/// Formats a node's display label, falling back to its numeric ID if missing.
pub(crate) fn node_label(graph: &Graph, id: NodeId) -> String {
    graph
        .node(id)
        .map(|n| n.label.clone())
        .unwrap_or_else(|| format!("#{id}"))
}

/// Formats a finite numeric weight cleanly for explanatory step messages.
pub(crate) fn format_num(value: f64) -> String {
    if value.fract().abs() < 1e-9 {
        format!("{}", value.round() as i64)
    } else {
        let s = format!("{value:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Validates that the graph is non-empty and that start (and optional target) nodes exist.
pub(crate) fn validate_params(graph: &Graph, params: &AlgorithmParams) -> Result<(), AlgorithmError> {
    if graph.is_empty() {
        return Err(AlgorithmError::EmptyGraph);
    }
    if !graph.contains_node(params.start) {
        return Err(AlgorithmError::Graph(GraphError::NodeNotFound(params.start)));
    }
    if let Some(target) = params.target {
        if !graph.contains_node(target) {
            return Err(AlgorithmError::Graph(GraphError::NodeNotFound(target)));
        }
    }
    Ok(())
}
