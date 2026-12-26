//! `graph-studio-wasm`
//!
//! Capa de integración con el navegador compilada a WebAssembly:
//! - Bindings públicos expuestos a JavaScript/TypeScript vía `wasm-bindgen`.
//! - Renderizador gráfico sobre HTML5 Canvas 2D (o WebGL en el futuro).
//! - Controlador de interacción (pan, zoom, selección, drag & drop, undo/redo).

pub mod bindings;
pub mod error;
pub mod interaction;
pub mod renderer;

// TODO: Exponer la función de inicialización `#[wasm_bindgen(start)]` y configurar
// `console_error_panic_hook` cuando comience la implementación.
