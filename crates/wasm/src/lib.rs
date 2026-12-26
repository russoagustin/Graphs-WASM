//! `graph-studio-wasm`
//!
//! Browser integration layer compiled to WebAssembly:
//! - Public bindings exposed to JavaScript/TypeScript via `wasm-bindgen`.
//! - Graphics renderer on HTML5 Canvas 2D (or WebGL in the future).
//! - Interaction controller (pan, zoom, selection, drag & drop, undo/redo).

pub mod bindings;
pub mod error;
pub mod interaction;
pub mod renderer;

// TODO: Expose the `#[wasm_bindgen(start)]` initialization function and configure
// `console_error_panic_hook` when implementation begins.
