//! Graph representation (directed, undirected, weighted, multigraphs).
//!
//! Uses integer newtype identifiers (`NodeId`, `EdgeId`) stored in internal maps
//! so the structure stays easy to mutate, serialize, and inspect across WASM boundaries.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

/// Unique identifier for a node within a [`Graph`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NodeId(pub u32);

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Unique identifier for an edge within a [`Graph`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EdgeId(pub u32);

impl fmt::Display for EdgeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Node data including label and 2D world position.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub label: String,
    pub x: f64,
    pub y: f64,
}

/// Edge connecting two nodes with a numeric weight.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Edge {
    pub id: EdgeId,
    pub source: NodeId,
    pub target: NodeId,
    pub weight: f64,
}

/// Errors produced by graph operations and validation.
#[derive(Debug, Clone, PartialEq)]
pub enum GraphError {
    NodeNotFound(NodeId),
    EdgeNotFound(EdgeId),
    DuplicateNodeId(NodeId),
    DuplicateEdgeId(EdgeId),
    InvalidWeight(f64),
    InvalidCoordinates { x: f64, y: f64 },
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NodeNotFound(id) => write!(f, "node {id} not found"),
            Self::EdgeNotFound(id) => write!(f, "edge {id} not found"),
            Self::DuplicateNodeId(id) => write!(f, "duplicate node id {id}"),
            Self::DuplicateEdgeId(id) => write!(f, "duplicate edge id {id}"),
            Self::InvalidWeight(w) => write!(f, "invalid edge weight {w} (must be finite)"),
            Self::InvalidCoordinates { x, y } => {
                write!(f, "invalid node coordinates ({x}, {y}) (must be finite)")
            }
        }
    }
}

impl std::error::Error for GraphError {}

/// Graph container supporting directed/undirected edges, weights, self-loops, and parallel edges.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Graph {
    pub directed: bool,
    nodes: HashMap<NodeId, Node>,
    edges: HashMap<EdgeId, Edge>,
    adjacency: HashMap<NodeId, Vec<EdgeId>>,
    next_node_id: u32,
    next_edge_id: u32,
}

impl Graph {
    /// Creates an empty graph.
    pub fn new(directed: bool) -> Self {
        Self {
            directed,
            nodes: HashMap::new(),
            edges: HashMap::new(),
            adjacency: HashMap::new(),
            next_node_id: 0,
            next_edge_id: 0,
        }
    }

    /// Reconstructs a graph from explicit node and edge lists, validating invariants.
    ///
    /// ID counters are set strictly higher than the largest existing ID so future insertions
    /// never collide with restored elements.
    pub fn from_parts(
        directed: bool,
        nodes: Vec<Node>,
        edges: Vec<Edge>,
    ) -> Result<Self, GraphError> {
        let mut graph = Self::new(directed);
        let mut max_node_id: Option<u32> = None;
        let mut max_edge_id: Option<u32> = None;

        for node in nodes {
            validate_coordinates(node.x, node.y)?;
            if graph.nodes.contains_key(&node.id) {
                return Err(GraphError::DuplicateNodeId(node.id));
            }
            max_node_id = Some(max_node_id.map_or(node.id.0, |m| m.max(node.id.0)));
            graph.adjacency.insert(node.id, Vec::new());
            graph.nodes.insert(node.id, node);
        }

        for edge in edges {
            validate_weight(edge.weight)?;
            if graph.edges.contains_key(&edge.id) {
                return Err(GraphError::DuplicateEdgeId(edge.id));
            }
            if !graph.nodes.contains_key(&edge.source) {
                return Err(GraphError::NodeNotFound(edge.source));
            }
            if !graph.nodes.contains_key(&edge.target) {
                return Err(GraphError::NodeNotFound(edge.target));
            }
            max_edge_id = Some(max_edge_id.map_or(edge.id.0, |m| m.max(edge.id.0)));
            graph.insert_adjacency(edge.id, edge.source, edge.target);
            graph.edges.insert(edge.id, edge);
        }

        graph.next_node_id = max_node_id.map_or(0, |m| m.saturating_add(1));
        graph.next_edge_id = max_edge_id.map_or(0, |m| m.saturating_add(1));
        Ok(graph)
    }

    /// Adds a new node and returns its assigned [`NodeId`].
    pub fn add_node(&mut self, label: impl Into<String>, x: f64, y: f64) -> NodeId {
        let id = NodeId(self.next_node_id);
        self.next_node_id += 1;
        self.nodes.insert(
            id,
            Node {
                id,
                label: label.into(),
                x,
                y,
            },
        );
        self.adjacency.insert(id, Vec::new());
        id
    }

    /// Adds a new node after validating that its coordinates are finite.
    pub fn try_add_node(
        &mut self,
        label: impl Into<String>,
        x: f64,
        y: f64,
    ) -> Result<NodeId, GraphError> {
        validate_coordinates(x, y)?;
        Ok(self.add_node(label, x, y))
    }

    /// Returns a reference to a node by ID.
    pub fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(&id)
    }

    /// Returns a mutable reference to a node by ID.
    pub fn node_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        self.nodes.get_mut(&id)
    }

    /// Updates a node's label and coordinates.
    pub fn update_node(
        &mut self,
        id: NodeId,
        label: impl Into<String>,
        x: f64,
        y: f64,
    ) -> Result<(), GraphError> {
        validate_coordinates(x, y)?;
        let node = self
            .nodes
            .get_mut(&id)
            .ok_or(GraphError::NodeNotFound(id))?;
        node.label = label.into();
        node.x = x;
        node.y = y;
        Ok(())
    }

    /// Updates only a node's label.
    pub fn set_node_label(
        &mut self,
        id: NodeId,
        label: impl Into<String>,
    ) -> Result<(), GraphError> {
        let node = self
            .nodes
            .get_mut(&id)
            .ok_or(GraphError::NodeNotFound(id))?;
        node.label = label.into();
        Ok(())
    }

    /// Updates only a node's 2D world coordinates.
    pub fn set_node_position(&mut self, id: NodeId, x: f64, y: f64) -> Result<(), GraphError> {
        validate_coordinates(x, y)?;
        let node = self
            .nodes
            .get_mut(&id)
            .ok_or(GraphError::NodeNotFound(id))?;
        node.x = x;
        node.y = y;
        Ok(())
    }

    /// Removes a node and all incident edges (both incoming and outgoing).
    pub fn remove_node(&mut self, id: NodeId) -> Result<Node, GraphError> {
        if !self.nodes.contains_key(&id) {
            return Err(GraphError::NodeNotFound(id));
        }

        // Collect every edge touching `id` so directed incoming edges are also cleaned up.
        let incident_ids: Vec<EdgeId> = self
            .edges
            .values()
            .filter(|edge| edge.source == id || edge.target == id)
            .map(|edge| edge.id)
            .collect();

        for edge_id in incident_ids {
            let _ = self.remove_edge(edge_id);
        }

        self.adjacency.remove(&id);
        self.nodes.remove(&id).ok_or(GraphError::NodeNotFound(id))
    }

    /// Adds an edge between `source` and `target` with the given finite `weight`.
    ///
    /// Parallel edges and self-loops are permitted.
    pub fn add_edge(
        &mut self,
        source: NodeId,
        target: NodeId,
        weight: f64,
    ) -> Result<EdgeId, GraphError> {
        validate_weight(weight)?;
        if !self.nodes.contains_key(&source) {
            return Err(GraphError::NodeNotFound(source));
        }
        if !self.nodes.contains_key(&target) {
            return Err(GraphError::NodeNotFound(target));
        }

        let id = EdgeId(self.next_edge_id);
        self.next_edge_id += 1;
        let edge = Edge {
            id,
            source,
            target,
            weight,
        };
        self.insert_adjacency(id, source, target);
        self.edges.insert(id, edge);
        Ok(id)
    }

    /// Returns a reference to an edge by ID.
    pub fn edge(&self, id: EdgeId) -> Option<&Edge> {
        self.edges.get(&id)
    }

    /// Updates the weight of an existing edge.
    pub fn set_edge_weight(&mut self, id: EdgeId, weight: f64) -> Result<(), GraphError> {
        validate_weight(weight)?;
        let edge = self
            .edges
            .get_mut(&id)
            .ok_or(GraphError::EdgeNotFound(id))?;
        edge.weight = weight;
        Ok(())
    }

    /// Removes an edge by ID and updates adjacency lists.
    pub fn remove_edge(&mut self, id: EdgeId) -> Result<Edge, GraphError> {
        let edge = self.edges.remove(&id).ok_or(GraphError::EdgeNotFound(id))?;
        self.remove_from_adjacency(edge.source, id);
        if !self.directed && edge.source != edge.target {
            self.remove_from_adjacency(edge.target, id);
        }
        Ok(edge)
    }

    /// Returns `true` if a node with the given ID exists.
    pub fn contains_node(&self, id: NodeId) -> bool {
        self.nodes.contains_key(&id)
    }

    /// Returns `true` if an edge with the given ID exists.
    pub fn contains_edge(&self, id: EdgeId) -> bool {
        self.edges.contains_key(&id)
    }

    /// Returns `true` if at least one edge connects `source` to `target`
    /// (respecting graph directionality).
    pub fn has_edge(&self, source: NodeId, target: NodeId) -> bool {
        let Some(adj) = self.adjacency.get(&source) else {
            return false;
        };
        adj.iter().any(|edge_id| {
            self.edges.get(edge_id).is_some_and(|edge| {
                if self.directed {
                    edge.source == source && edge.target == target
                } else {
                    (edge.source == source && edge.target == target)
                        || (edge.source == target && edge.target == source)
                }
            })
        })
    }

    /// Returns the total number of nodes.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Returns the total number of edges.
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// Returns `true` if the graph contains no nodes.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Removes all nodes and edges while preserving ID counters and directionality.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.edges.clear();
        self.adjacency.clear();
    }

    /// Iterates over all nodes in the graph.
    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.nodes.values()
    }

    /// Iterates over all edges in the graph.
    pub fn edges(&self) -> impl Iterator<Item = &Edge> {
        self.edges.values()
    }

    /// Returns the adjacency slice for `id` (outgoing edges if directed, all incident if undirected).
    pub fn incident_edges(&self, id: NodeId) -> Option<&[EdgeId]> {
        self.adjacency.get(&id).map(Vec::as_slice)
    }

    /// Returns the number of incident/outgoing edges stored in `id`'s adjacency list.
    pub fn degree(&self, id: NodeId) -> Option<usize> {
        self.adjacency.get(&id).map(Vec::len)
    }

    /// Returns `(neighbor_id, edge_id)` pairs reachable from `id` in one step.
    pub fn neighbors(&self, id: NodeId) -> Result<Vec<(NodeId, EdgeId)>, GraphError> {
        let adj = self
            .adjacency
            .get(&id)
            .ok_or(GraphError::NodeNotFound(id))?;
        let mut result = Vec::with_capacity(adj.len());
        for &edge_id in adj {
            if let Some(edge) = self.edges.get(&edge_id) {
                let other = if edge.source == id {
                    edge.target
                } else {
                    edge.source
                };
                result.push((other, edge_id));
            }
        }
        Ok(result)
    }

    fn insert_adjacency(&mut self, edge_id: EdgeId, source: NodeId, target: NodeId) {
        if let Some(list) = self.adjacency.get_mut(&source) {
            list.push(edge_id);
        }
        if !self.directed && source != target {
            if let Some(list) = self.adjacency.get_mut(&target) {
                list.push(edge_id);
            }
        }
    }

    fn remove_from_adjacency(&mut self, node_id: NodeId, edge_id: EdgeId) {
        if let Some(list) = self.adjacency.get_mut(&node_id) {
            list.retain(|&id| id != edge_id);
        }
    }
}

impl Default for Graph {
    fn default() -> Self {
        Self::new(false)
    }
}

fn validate_weight(weight: f64) -> Result<(), GraphError> {
    if weight.is_finite() {
        Ok(())
    } else {
        Err(GraphError::InvalidWeight(weight))
    }
}

fn validate_coordinates(x: f64, y: f64) -> Result<(), GraphError> {
    if x.is_finite() && y.is_finite() {
        Ok(())
    } else {
        Err(GraphError::InvalidCoordinates { x, y })
    }
}
