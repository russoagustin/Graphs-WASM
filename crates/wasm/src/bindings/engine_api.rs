//! Bindings for selecting, executing, and stepping through algorithms.

use crate::error::StudioError;
use crate::GraphStudio;
use graph_studio_core::algorithms::{catalog, run_algorithm, AlgorithmParams};
use graph_studio_core::execution::{EdgeState, NodeState, RunnerView, Snapshot};
use graph_studio_core::structures::graph::NodeId;
use serde::Serialize;
use serde_wasm_bindgen::Serializer;
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

/// JS-compatible DTO for [`Snapshot`] with stringified map keys so
/// `serde_wasm_bindgen::Serializer::json_compatible()` emits plain JS objects.
#[derive(Debug, Clone, Serialize)]
struct SnapshotDto {
    step_index: usize,
    node_states: BTreeMap<String, NodeState>,
    edge_states: BTreeMap<String, EdgeState>,
    distances: BTreeMap<String, Option<f64>>,
    parents: BTreeMap<String, Option<NodeId>>,
    queue: Vec<NodeId>,
    stack: Vec<NodeId>,
    visit_order: Vec<NodeId>,
    message: String,
    pseudocode_line: Option<usize>,
    finished: bool,
}

impl From<Snapshot> for SnapshotDto {
    fn from(s: Snapshot) -> Self {
        Self {
            step_index: s.step_index,
            node_states: s
                .node_states
                .into_iter()
                .map(|(k, v)| (k.0.to_string(), v))
                .collect(),
            edge_states: s
                .edge_states
                .into_iter()
                .map(|(k, v)| (k.0.to_string(), v))
                .collect(),
            distances: s
                .distances
                .into_iter()
                .map(|(k, v)| (k.0.to_string(), v))
                .collect(),
            parents: s
                .parents
                .into_iter()
                .map(|(k, v)| (k.0.to_string(), v))
                .collect(),
            queue: s.queue,
            stack: s.stack,
            visit_order: s.visit_order,
            message: s.message,
            pseudocode_line: s.pseudocode_line,
            finished: s.finished,
        }
    }
}

/// JS-compatible DTO for [`RunnerView`].
#[derive(Debug, Clone, Serialize)]
struct RunnerViewDto {
    algorithm_id: String,
    algorithm_name: String,
    category: String,
    complexity: String,
    start_node: NodeId,
    target_node: Option<NodeId>,
    pseudocode: Vec<String>,
    summary: String,
    cursor: usize,
    total_steps: usize,
    playing: bool,
    speed: f64,
    snapshot: SnapshotDto,
}

impl From<RunnerView> for RunnerViewDto {
    fn from(v: RunnerView) -> Self {
        Self {
            algorithm_id: v.algorithm_id,
            algorithm_name: v.algorithm_name,
            category: v.category,
            complexity: v.complexity,
            start_node: v.start_node,
            target_node: v.target_node,
            pseudocode: v.pseudocode,
            summary: v.summary,
            cursor: v.cursor,
            total_steps: v.total_steps,
            playing: v.playing,
            speed: v.speed,
            snapshot: v.snapshot.into(),
        }
    }
}

#[wasm_bindgen]
impl GraphStudio {
    /// Returns metadata for all registered algorithms.
    pub fn available_algorithms(&self) -> Result<JsValue, JsValue> {
        Self::to_js(&catalog())
    }

    /// Runs an algorithm on the current graph and loads the recorded execution trace.
    pub fn run_algorithm(
        &mut self,
        algorithm_id: &str,
        start_node: u32,
        target_node: Option<u32>,
    ) -> Result<(), JsValue> {
        let params = AlgorithmParams {
            start: NodeId(start_node),
            target: target_node.map(NodeId),
        };
        let trace = run_algorithm(algorithm_id, &self.graph, &params).map_err(StudioError::from)?;
        self.runner.load(trace);
        // Advance immediately to step 1 so the user sees initial highlights right away.
        let _ = self.runner.step_forward();
        self.render_if_attached()?;
        Ok(())
    }

    /// Clears the active execution trace and restores normal editing colors.
    pub fn stop_algorithm(&mut self) -> Result<(), JsValue> {
        self.runner.clear();
        self.render_if_attached()?;
        Ok(())
    }

    /// Advances the execution timeline by one step.
    pub fn step_forward(&mut self) -> Result<bool, JsValue> {
        let changed = self.runner.step_forward();
        if changed {
            self.render_if_attached()?;
        }
        Ok(changed)
    }

    /// Rewinds the execution timeline by one step.
    pub fn step_backward(&mut self) -> Result<bool, JsValue> {
        let changed = self.runner.step_backward();
        if changed {
            self.render_if_attached()?;
        }
        Ok(changed)
    }

    /// Jumps directly to `index` (`0` = initial state, `total_steps` = final state).
    pub fn jump_to_step(&mut self, index: usize) -> Result<bool, JsValue> {
        let changed = self.runner.jump_to(index);
        if changed {
            self.render_if_attached()?;
        }
        Ok(changed)
    }

    /// Resets the execution timeline back to step `0` and pauses playback.
    pub fn reset_execution(&mut self) -> Result<bool, JsValue> {
        let changed = self.runner.reset();
        if changed {
            self.render_if_attached()?;
        }
        Ok(changed)
    }

    /// Sets whether playback is currently active.
    pub fn set_execution_playing(&mut self, playing: bool) -> Result<(), JsValue> {
        self.runner.set_playing(playing);
        Ok(())
    }

    /// Sets the playback speed multiplier (clamped to `[0.25, 4.0]`).
    pub fn set_execution_speed(&mut self, speed: f64) -> Result<(), JsValue> {
        if !self.runner.set_speed(speed) {
            return Err(StudioError::InvalidInput("speed must be a positive finite number".into()).into());
        }
        Ok(())
    }

    /// Returns the active [`RunnerView`] snapshot, or `null` if no trace is loaded.
    pub fn get_execution_snapshot(&self) -> Result<JsValue, JsValue> {
        let serializer = Serializer::json_compatible();
        let dto = self.runner.view().map(RunnerViewDto::from);
        dto.serialize(&serializer)
            .map_err(|err| JsValue::from_str(&err.to_string()))
    }
}
