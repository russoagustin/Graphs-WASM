# Suggested Roadmap

Proposed incremental plan to move from the current scaffold to a functional MVP.

## Phase 1 — Graph Core and Serialization
- Define base types in `crates/core/src/structures/graph.rs`.
- Implement CRUD operations and validations with tests in `graph_tests.rs`.
- Define the JSON schema in `crates/core/src/io/serialization.rs`.

## Phase 2 — Interactive Canvas and WASM Bridge
- Implement camera, theme, and basic drawing in `crates/wasm/src/renderer/`.
- Implement hit-testing and editing tools (`select`, `add node`, `add edge`, `move`, `delete`, `pan`).
- Connect `web/src/bridge/wasm_loader.ts` with `crates/wasm/src/bindings/`.

## Phase 3 — Step-by-Step Execution Engine
- Design `ExecutionStep`, `Snapshot`, and `Runner` in `crates/core/src/execution/`.
- Implement initial traversal (`BFS`, `DFS`) and shortest-path (`Dijkstra`) algorithms.
- Build playback controls and inspector panel in `web/src/ui/`.

## Phase 4 — Advanced Algorithms and Layouts
- Add `A*`, `Bellman-Ford`, `Floyd-Warshall`, `Kruskal`, `Prim`, `Kahn`, `Tarjan`/`Kosaraju`.
- Implement automatic layouts (`force_directed`, `hierarchical`, `grid`).
- Add Undo/Redo in `crates/wasm/src/interaction/history.rs`.

## Phase 5 — External Formats and Additional Structures
- Import/export Graphviz DOT, adjacency matrices, and adjacency lists.
- Add visualization for trees (BST/AVL/heap), linked lists, stacks, and queues.
- Add example graphs in `examples/`.
