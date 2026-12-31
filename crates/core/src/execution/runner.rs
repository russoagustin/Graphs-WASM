//! Execution controller (`Runner`) and step timeline.

use crate::execution::state::Snapshot;
use crate::execution::step::ExecutionStep;
use crate::structures::graph::NodeId;
use serde::{Deserialize, Serialize};

/// Minimum allowed playback speed multiplier.
pub const MIN_SPEED: f64 = 0.25;
/// Maximum allowed playback speed multiplier.
pub const MAX_SPEED: f64 = 4.0;

/// Recorded execution trace produced by running an algorithm on a graph.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExecutionTrace {
    pub algorithm_id: String,
    pub algorithm_name: String,
    pub category: String,
    pub complexity: String,
    pub start_node: NodeId,
    pub target_node: Option<NodeId>,
    pub pseudocode: Vec<String>,
    pub steps: Vec<ExecutionStep>,
    pub summary: String,
}

/// Serializable state of the [`Runner`] paired with the active [`Snapshot`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunnerView {
    pub algorithm_id: String,
    pub algorithm_name: String,
    pub category: String,
    pub complexity: String,
    pub start_node: NodeId,
    pub target_node: Option<NodeId>,
    pub pseudocode: Vec<String>,
    pub summary: String,
    pub cursor: usize,
    pub total_steps: usize,
    pub playing: bool,
    pub speed: f64,
    pub snapshot: Snapshot,
}

/// Stateful timeline controller supporting O(1) forward/backward stepping and random seeking.
#[derive(Debug, Clone, Default)]
pub struct Runner {
    trace: Option<ExecutionTrace>,
    snapshots: Vec<Snapshot>,
    cursor: usize,
    playing: bool,
    speed: f64,
}

impl Runner {
    /// Creates an idle runner with default `1.0x` playback speed.
    pub fn new() -> Self {
        Self {
            trace: None,
            snapshots: Vec::new(),
            cursor: 0,
            playing: false,
            speed: 1.0,
        }
    }

    /// Loads a new execution trace, precomputing all snapshots for O(1) scrubbing.
    pub fn load(&mut self, trace: ExecutionTrace) {
        let total = trace.steps.len();
        let mut snapshots = Vec::with_capacity(total + 1);
        let initial_msg = format!(
            "Ready to run {} from node {}. {} steps recorded.",
            trace.algorithm_name, trace.start_node, total
        );
        let mut current = Snapshot::initial(initial_msg);
        snapshots.push(current.clone());

        for (i, step) in trace.steps.iter().enumerate() {
            let is_last = i + 1 == total;
            current = current.apply_step(step, is_last);
            snapshots.push(current.clone());
        }

        self.trace = Some(trace);
        self.snapshots = snapshots;
        self.cursor = 0;
        self.playing = false;
    }

    /// Clears the loaded trace and stops playback.
    pub fn clear(&mut self) {
        self.trace = None;
        self.snapshots.clear();
        self.cursor = 0;
        self.playing = false;
    }

    /// Returns `true` if a trace is currently loaded.
    pub fn has_trace(&self) -> bool {
        self.trace.is_some()
    }

    /// Returns the loaded trace, if any.
    pub fn trace(&self) -> Option<&ExecutionTrace> {
        self.trace.as_ref()
    }

    /// Returns the total number of steps in the loaded trace.
    pub fn total_steps(&self) -> usize {
        self.trace.as_ref().map_or(0, |t| t.steps.len())
    }

    /// Returns the current cursor (`0` = initial state, `total_steps()` = finished).
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Returns whether playback is currently marked as playing.
    pub fn is_playing(&self) -> bool {
        self.playing
    }

    /// Returns the current playback speed multiplier.
    pub fn speed(&self) -> f64 {
        if self.speed.is_finite() && self.speed > 0.0 {
            self.speed
        } else {
            1.0
        }
    }

    /// Returns `true` if the cursor is at step `0`.
    pub fn is_at_start(&self) -> bool {
        self.cursor == 0
    }

    /// Returns `true` if the cursor is at the final step.
    pub fn is_at_end(&self) -> bool {
        self.cursor >= self.total_steps()
    }

    /// Returns the snapshot at the current cursor, if a trace is loaded.
    pub fn current_snapshot(&self) -> Option<&Snapshot> {
        self.snapshots.get(self.cursor)
    }

    /// Builds a serializable view combining trace metadata, runner state, and current snapshot.
    pub fn view(&self) -> Option<RunnerView> {
        let trace = self.trace.as_ref()?;
        let snapshot = self.snapshots.get(self.cursor)?.clone();
        Some(RunnerView {
            algorithm_id: trace.algorithm_id.clone(),
            algorithm_name: trace.algorithm_name.clone(),
            category: trace.category.clone(),
            complexity: trace.complexity.clone(),
            start_node: trace.start_node,
            target_node: trace.target_node,
            pseudocode: trace.pseudocode.clone(),
            summary: trace.summary.clone(),
            cursor: self.cursor,
            total_steps: trace.steps.len(),
            playing: self.playing,
            speed: self.speed(),
            snapshot,
        })
    }

    /// Advances by one step. Stops playback automatically when reaching the end.
    pub fn step_forward(&mut self) -> bool {
        let total = self.total_steps();
        if self.trace.is_none() || self.cursor >= total {
            self.playing = false;
            return false;
        }
        self.cursor += 1;
        if self.cursor >= total {
            self.playing = false;
        }
        true
    }

    /// Rewinds by one step.
    pub fn step_backward(&mut self) -> bool {
        if self.trace.is_none() || self.cursor == 0 {
            return false;
        }
        self.cursor -= 1;
        true
    }

    /// Jumps to a specific step index (clamped to `0..=total_steps()`).
    pub fn jump_to(&mut self, index: usize) -> bool {
        if self.trace.is_none() {
            return false;
        }
        let target = index.min(self.total_steps());
        if target == self.cursor {
            return false;
        }
        self.cursor = target;
        if self.cursor >= self.total_steps() {
            self.playing = false;
        }
        true
    }

    /// Resets the cursor back to step `0` and pauses playback.
    pub fn reset(&mut self) -> bool {
        let changed = self.cursor != 0 || self.playing;
        self.cursor = 0;
        self.playing = false;
        changed
    }

    /// Updates playback state (refuses to play if no trace is loaded).
    pub fn set_playing(&mut self, playing: bool) {
        if !self.has_trace() {
            self.playing = false;
            return;
        }
        if playing && self.is_at_end() {
            self.cursor = 0;
        }
        self.playing = playing;
    }

    /// Toggles play/pause and returns the new playing state.
    pub fn toggle_play(&mut self) -> bool {
        let next = !self.playing;
        self.set_playing(next);
        self.playing
    }

    /// Sets playback speed multiplier, clamped to `[MIN_SPEED, MAX_SPEED]`.
    pub fn set_speed(&mut self, speed: f64) -> bool {
        if !speed.is_finite() || speed <= 0.0 {
            return false;
        }
        self.speed = speed.clamp(MIN_SPEED, MAX_SPEED);
        true
    }
}
