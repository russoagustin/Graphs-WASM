//! Catalog of executable algorithms over the data structures.

pub mod mst;
pub mod shortest_path;
pub mod topological;
pub mod traits;
pub mod traversal;

pub use shortest_path::Dijkstra;
pub use traits::{catalog, run_algorithm, Algorithm, AlgorithmError, AlgorithmMetadata, AlgorithmParams};
pub use traversal::{Bfs, Dfs};
