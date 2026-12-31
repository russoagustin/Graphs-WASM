//! Point-in-time algorithm state (`Snapshot`) at a given step.

use crate::execution::step::{EdgeState, ExecutionEvent, ExecutionStep, NodeState};
use crate::structures::graph::{EdgeId, NodeId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Complete visual and auxiliary state of an algorithm at a specific point in its trace.
///
/// Using `BTreeMap` ensures deterministic iteration and JSON serialization order.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Snapshot {
    /// Number of steps applied (`0` = initial state before the first step).
    pub step_index: usize,
    pub node_states: BTreeMap<NodeId, NodeState>,
    pub edge_states: BTreeMap<EdgeId, EdgeState>,
    /// Current best-known distance per node (`None` represents infinity).
    pub distances: BTreeMap<NodeId, Option<f64>>,
    /// Current parent pointer per node in the search/shortest-path tree.
    pub parents: BTreeMap<NodeId, Option<NodeId>>,
    /// Frontier contents for queue-based algorithms (BFS, Dijkstra priority queue).
    pub queue: Vec<NodeId>,
    /// Frontier contents for stack-based algorithms (DFS).
    pub stack: Vec<NodeId>,
    /// Order in which nodes were visited or settled.
    pub visit_order: Vec<NodeId>,
    pub message: String,
    pub pseudocode_line: Option<usize>,
    pub finished: bool,
}

impl Snapshot {
    /// Creates an empty initial snapshot for step `0`.
    pub fn initial(message: impl Into<String>) -> Self {
        Self {
            step_index: 0,
            message: message.into(),
            ..Self::default()
        }
    }

    /// Returns a new snapshot produced by applying `step` onto a clone of `self`.
    pub fn apply_step(&self, step: &ExecutionStep, is_last: bool) -> Self {
        let mut next = self.clone();
        next.step_index = step.index + 1;
        next.message = step.message.clone();
        next.pseudocode_line = step.pseudocode_line;
        for event in &step.events {
            next.apply_event(event);
        }
        next.finished = is_last;
        next
    }

    /// Mutates this snapshot in-place according to a single [`ExecutionEvent`].
    pub fn apply_event(&mut self, event: &ExecutionEvent) {
        match event {
            ExecutionEvent::HighlightNode { node, state } => {
                if *state == NodeState::Default {
                    self.node_states.remove(node);
                } else {
                    self.node_states.insert(*node, *state);
                }
            }
            ExecutionEvent::HighlightEdge { edge, state } => {
                if *state == EdgeState::Default {
                    self.edge_states.remove(edge);
                } else {
                    self.edge_states.insert(*edge, *state);
                }
            }
            ExecutionEvent::SetDistance { node, distance } => {
                self.distances.insert(*node, *distance);
            }
            ExecutionEvent::SetParent { node, parent } => {
                self.parents.insert(*node, *parent);
            }
            ExecutionEvent::SetQueue { items } => {
                self.queue = items.clone();
            }
            ExecutionEvent::SetStack { items } => {
                self.stack = items.clone();
            }
            ExecutionEvent::SetOrder { items } => {
                self.visit_order = items.clone();
            }
            ExecutionEvent::Message { text } => {
                self.message = text.clone();
            }
            ExecutionEvent::PseudocodeLine { line } => {
                self.pseudocode_line = Some(*line);
            }
        }
    }
}
