//! `graph-studio-wasm`
//!
//! Browser integration layer compiled to WebAssembly:
//! - Public bindings exposed to JavaScript/TypeScript via `wasm-bindgen`.
//! - Graphics renderer on HTML5 Canvas 2D.
//! - Interaction controller (pan, zoom, selection, drag & drop, editing tools).

pub mod bindings;
pub mod error;
pub mod interaction;
pub mod renderer;

use crate::error::StudioError;
use crate::interaction::controller::InteractionController;
use crate::renderer::camera::Camera;
use crate::renderer::canvas::CanvasRenderer;
use crate::renderer::theme::{EdgeVisualState, NodeVisualState, Theme, ThemeKind};
use graph_studio_core::execution::{EdgeState, NodeState, Runner};
use graph_studio_core::io::serialization::GraphMetadata;
use graph_studio_core::structures::graph::Graph;
use wasm_bindgen::prelude::*;

/// Called automatically once the WebAssembly module is instantiated.
#[wasm_bindgen(start)]
pub fn start() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

/// Top-level studio state exposed to JavaScript/TypeScript via `wasm-bindgen`.
///
/// Domain-specific methods are implemented across:
/// - `bindings::graph_api` (CRUD, directedness, JSON import/export, snapshots)
/// - `bindings::renderer_api` (canvas binding, DPR resize, camera, tools, input events)
/// - `bindings::engine_api` (algorithm execution and playback timeline)
#[wasm_bindgen]
pub struct GraphStudio {
    pub(crate) graph: Graph,
    pub(crate) metadata: GraphMetadata,
    pub(crate) camera: Camera,
    pub(crate) theme_kind: ThemeKind,
    pub(crate) controller: InteractionController,
    pub(crate) renderer: Option<CanvasRenderer>,
    pub(crate) runner: Runner,
}

#[wasm_bindgen]
impl GraphStudio {
    /// Creates a new studio instance with an empty undirected graph.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            graph: Graph::new(false),
            metadata: GraphMetadata::default(),
            camera: Camera::default(),
            theme_kind: ThemeKind::Dark,
            controller: InteractionController::new(),
            renderer: None,
            runner: Runner::new(),
        }
    }
}

impl Default for GraphStudio {
    fn default() -> Self {
        Self::new()
    }
}

impl GraphStudio {
    /// Redraws the attached canvas if one is currently bound.
    pub(crate) fn render_if_attached(&self) -> Result<(), StudioError> {
        if let Some(renderer) = &self.renderer {
            let theme = Theme::for_kind(self.theme_kind);
            let mut render_state = self.controller.render_state();
            if let Some(snapshot) = self.runner.current_snapshot() {
                for (&node_id, &state) in &snapshot.node_states {
                    let visual = match state {
                        NodeState::Default => continue,
                        NodeState::Queued => NodeVisualState::Queued,
                        NodeState::Active => NodeVisualState::Active,
                        NodeState::Visited => NodeVisualState::Visited,
                        NodeState::Path => NodeVisualState::Path,
                    };
                    render_state.node_highlights.insert(node_id, visual);
                }
                for (&edge_id, &state) in &snapshot.edge_states {
                    let visual = match state {
                        EdgeState::Default => continue,
                        EdgeState::Active => EdgeVisualState::Active,
                        EdgeState::Visited => EdgeVisualState::Visited,
                        EdgeState::Path => EdgeVisualState::Path,
                    };
                    render_state.edge_highlights.insert(edge_id, visual);
                }
            }
            renderer.render(&self.graph, &self.camera, &theme, &render_state)?;
        }
        Ok(())
    }

    /// Serializes a value into a `JsValue` using `serde-wasm-bindgen`.
    pub(crate) fn to_js<T: serde::Serialize>(value: &T) -> Result<JsValue, JsValue> {
        serde_wasm_bindgen::to_value(value).map_err(|err| JsValue::from_str(&err.to_string()))
    }
}
