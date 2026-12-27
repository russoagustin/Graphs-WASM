//! Bindings for selecting, executing, and stepping through algorithms.
//!
//! Full execution engine integration is scheduled for Phase 3.

use crate::GraphStudio;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl GraphStudio {
    /// Returns the list of registered algorithms (populated in Phase 3).
    pub fn available_algorithms(&self) -> Result<JsValue, JsValue> {
        let empty: Vec<&str> = Vec::new();
        Self::to_js(&empty)
    }
}
