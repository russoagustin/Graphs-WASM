//! Error types and conversion to `JsValue` across the WASM/JS boundary.

use graph_studio_core::algorithms::AlgorithmError;
use graph_studio_core::io::serialization::SerializationError;
use graph_studio_core::structures::graph::GraphError;
use std::fmt;
use wasm_bindgen::JsValue;

/// Unified error type returned by `graph-studio-wasm` operations.
#[derive(Debug)]
pub enum StudioError {
    Graph(GraphError),
    Algorithm(AlgorithmError),
    Serialization(SerializationError),
    Canvas(String),
    InvalidTool(String),
    InvalidTheme(String),
    InvalidInput(String),
}

impl fmt::Display for StudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Graph(err) => write!(f, "{err}"),
            Self::Algorithm(err) => write!(f, "{err}"),
            Self::Serialization(err) => write!(f, "{err}"),
            Self::Canvas(msg) => write!(f, "canvas error: {msg}"),
            Self::InvalidTool(name) => write!(f, "unknown tool '{name}'"),
            Self::InvalidTheme(name) => write!(f, "unknown theme '{name}'"),
            Self::InvalidInput(msg) => write!(f, "invalid input: {msg}"),
        }
    }
}

impl std::error::Error for StudioError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Graph(err) => Some(err),
            Self::Algorithm(err) => Some(err),
            Self::Serialization(err) => Some(err),
            Self::Canvas(_)
            | Self::InvalidTool(_)
            | Self::InvalidTheme(_)
            | Self::InvalidInput(_) => None,
        }
    }
}

impl From<GraphError> for StudioError {
    fn from(err: GraphError) -> Self {
        Self::Graph(err)
    }
}

impl From<AlgorithmError> for StudioError {
    fn from(err: AlgorithmError) -> Self {
        Self::Algorithm(err)
    }
}

impl From<SerializationError> for StudioError {
    fn from(err: SerializationError) -> Self {
        Self::Serialization(err)
    }
}

impl From<StudioError> for JsValue {
    fn from(err: StudioError) -> Self {
        JsValue::from_str(&err.to_string())
    }
}
