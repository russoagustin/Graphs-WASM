//! `graph-studio-core`
//!
//! Pure Rust library (independent of WebAssembly) containing:
//! - Data structures (primarily graphs, plus trees, linked lists, stacks/queues).
//! - Algorithms and step-by-step trace generation for visualization.
//! - Automatic positioning engines (layouts).
//! - Serialization and import/export of structures.

pub mod algorithms;
pub mod execution;
pub mod io;
pub mod layout;
pub mod structures;
