//! Step-by-step execution model for inspection and animation.

pub mod runner;
pub mod state;
pub mod step;

pub use runner::{ExecutionTrace, Runner, RunnerView, MAX_SPEED, MIN_SPEED};
pub use state::Snapshot;
pub use step::{EdgeState, ExecutionEvent, ExecutionStep, NodeState};
