//! `graph-studio-core`
//!
//! Biblioteca en Rust puro (independiente de WebAssembly) que contendrá:
//! - Estructuras de datos (principalmente grafos, además de árboles, listas, pilas/colas).
//! - Algoritmos y generación de trazas paso a paso para visualización.
//! - Motores de posicionamiento automático (layouts).
//! - Serialización e importación/exportación de estructuras.

pub mod algorithms;
pub mod execution;
pub mod io;
pub mod layout;
pub mod structures;
