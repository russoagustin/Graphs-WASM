//! Editing modes/tools (`Select`, `AddNode`, `AddEdge`, `Move`, `Delete`, `Pan`).

use crate::error::StudioError;
use graph_studio_core::structures::graph::{EdgeId, NodeId};
use serde::{Deserialize, Serialize};

/// Active editor tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    #[default]
    Select,
    AddNode,
    AddEdge,
    Move,
    Delete,
    Pan,
}

impl Tool {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Select => "select",
            Self::AddNode => "add_node",
            Self::AddEdge => "add_edge",
            Self::Move => "move",
            Self::Delete => "delete",
            Self::Pan => "pan",
        }
    }

    pub fn parse(value: &str) -> Result<Self, StudioError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "select" => Ok(Self::Select),
            "add_node" | "add-node" => Ok(Self::AddNode),
            "add_edge" | "add-edge" => Ok(Self::AddEdge),
            "move" => Ok(Self::Move),
            "delete" => Ok(Self::Delete),
            "pan" => Ok(Self::Pan),
            _ => Err(StudioError::InvalidTool(value.to_string())),
        }
    }
}

/// Currently selected or hovered graph element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum Selection {
    #[default]
    None,
    Node(NodeId),
    Edge(EdgeId),
}

impl Selection {
    pub fn node_id(self) -> Option<NodeId> {
        match self {
            Self::Node(id) => Some(id),
            _ => None,
        }
    }

    pub fn edge_id(self) -> Option<EdgeId> {
        match self {
            Self::Edge(id) => Some(id),
            _ => None,
        }
    }
}

/// Active pointer interaction state machine.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum DragState {
    #[default]
    Idle,
    Panning {
        last_sx: f64,
        last_sy: f64,
    },
    MovingNode {
        node_id: NodeId,
        offset_wx: f64,
        offset_wy: f64,
    },
    PendingEdge {
        source: NodeId,
        cursor_wx: f64,
        cursor_wy: f64,
    },
}
