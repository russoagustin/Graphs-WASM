//! Serialization and deserialization of the full document (graph + positions + metadata).
//!
//! Defines a versioned JSON schema storing nodes and edges as arrays so the output stays
//! human-readable, deterministic, and compatible with `serde_json`.

use crate::structures::graph::{Edge, Graph, GraphError, Node};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Current schema version for serialized [`GraphDocument`] files.
pub const SCHEMA_VERSION: u32 = 1;

/// Optional descriptive metadata stored alongside a serialized graph.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphMetadata {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Versioned JSON document representing a graph and its metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphDocument {
    pub version: u32,
    pub directed: bool,
    #[serde(default)]
    pub metadata: GraphMetadata,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

/// Errors that can occur when serializing or deserializing a [`GraphDocument`].
#[derive(Debug)]
pub enum SerializationError {
    UnsupportedVersion { found: u32, expected: u32 },
    Json(serde_json::Error),
    Graph(GraphError),
}

impl fmt::Display for SerializationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedVersion { found, expected } => {
                write!(
                    f,
                    "unsupported graph schema version {found} (expected {expected})"
                )
            }
            Self::Json(err) => write!(f, "json serialization error: {err}"),
            Self::Graph(err) => write!(f, "invalid graph data: {err}"),
        }
    }
}

impl std::error::Error for SerializationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::UnsupportedVersion { .. } => None,
            Self::Json(err) => Some(err),
            Self::Graph(err) => Some(err),
        }
    }
}

impl From<serde_json::Error> for SerializationError {
    fn from(err: serde_json::Error) -> Self {
        Self::Json(err)
    }
}

impl From<GraphError> for SerializationError {
    fn from(err: GraphError) -> Self {
        Self::Graph(err)
    }
}

impl GraphDocument {
    /// Builds a document from a [`Graph`], sorting nodes and edges by ID for deterministic output.
    pub fn from_graph(graph: &Graph, metadata: GraphMetadata) -> Self {
        let mut nodes: Vec<Node> = graph.nodes().cloned().collect();
        nodes.sort_by_key(|node| node.id);

        let mut edges: Vec<Edge> = graph.edges().cloned().collect();
        edges.sort_by_key(|edge| edge.id);

        Self {
            version: SCHEMA_VERSION,
            directed: graph.directed,
            metadata,
            nodes,
            edges,
        }
    }

    /// Validates the schema version and converts this document into a [`Graph`].
    pub fn into_graph(self) -> Result<Graph, SerializationError> {
        if self.version != SCHEMA_VERSION {
            return Err(SerializationError::UnsupportedVersion {
                found: self.version,
                expected: SCHEMA_VERSION,
            });
        }
        let graph = Graph::from_parts(self.directed, self.nodes, self.edges)?;
        Ok(graph)
    }

    /// Serializes the document to a compact JSON string.
    pub fn to_json(&self) -> Result<String, SerializationError> {
        Ok(serde_json::to_string(self)?)
    }

    /// Serializes the document to a pretty-printed JSON string.
    pub fn to_json_pretty(&self) -> Result<String, SerializationError> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    /// Parses a [`GraphDocument`] from a JSON string.
    pub fn from_json(json: &str) -> Result<Self, SerializationError> {
        Ok(serde_json::from_str(json)?)
    }
}

/// Serializes a [`Graph`] and its metadata directly to a compact JSON string.
pub fn export_graph_json(
    graph: &Graph,
    metadata: GraphMetadata,
) -> Result<String, SerializationError> {
    GraphDocument::from_graph(graph, metadata).to_json()
}

/// Parses and validates a JSON string into a [`Graph`] and its [`GraphMetadata`].
pub fn import_graph_json(json: &str) -> Result<(Graph, GraphMetadata), SerializationError> {
    let document = GraphDocument::from_json(json)?;
    let metadata = document.metadata.clone();
    let graph = document.into_graph()?;
    Ok((graph, metadata))
}
