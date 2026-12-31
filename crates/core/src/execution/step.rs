//! Atomic step definitions (`ExecutionStep`) and visual events.

use crate::structures::graph::{EdgeId, NodeId};
use serde::{Deserialize, Serialize};

/// Visual role assigned to a node during algorithm execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeState {
    Default,
    Queued,
    Active,
    Visited,
    Path,
}

/// Visual role assigned to an edge during algorithm execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeState {
    Default,
    Active,
    Visited,
    Path,
}

/// Atomic visualization event emitted by an algorithm step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ExecutionEvent {
    HighlightNode { node: NodeId, state: NodeState },
    HighlightEdge { edge: EdgeId, state: EdgeState },
    SetDistance { node: NodeId, distance: Option<f64> },
    SetParent { node: NodeId, parent: Option<NodeId> },
    SetQueue { items: Vec<NodeId> },
    SetStack { items: Vec<NodeId> },
    SetOrder { items: Vec<NodeId> },
    Message { text: String },
    PseudocodeLine { line: usize },
}

/// Single step in a recorded algorithm execution trace.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExecutionStep {
    pub index: usize,
    pub message: String,
    pub pseudocode_line: Option<usize>,
    pub events: Vec<ExecutionEvent>,
}

impl ExecutionStep {
    /// Creates a new step with an explanatory message, optional pseudocode line, and events.
    pub fn new(
        index: usize,
        message: impl Into<String>,
        pseudocode_line: Option<usize>,
        events: Vec<ExecutionEvent>,
    ) -> Self {
        Self {
            index,
            message: message.into(),
            pseudocode_line,
            events,
        }
    }
}
