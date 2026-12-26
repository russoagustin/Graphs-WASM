# Roadmap sugerido

Plan incremental propuesto para pasar del esqueleto actual a un MVP funcional.

## Fase 1 — Núcleo de grafos y serialización
- Definir tipos base en `crates/core/src/structures/graph.rs`.
- Implementar operaciones CRUD y validaciones con tests en `graph_tests.rs`.
- Definir esquema JSON en `crates/core/src/io/serialization.rs`.

## Fase 2 — Lienzo interactivo y puente WASM
- Implementar cámara, tema y dibujo básico en `crates/wasm/src/renderer/`.
- Implementar hit-testing y herramientas de edición (`select`, `add node`, `add edge`, `move`, `delete`, `pan`).
- Conectar `web/src/bridge/wasm_loader.ts` con `crates/wasm/src/bindings/`.

## Fase 3 — Motor de ejecución paso a paso
- Diseñar `ExecutionStep`, `Snapshot` y `Runner` en `crates/core/src/execution/`.
- Implementar primeros algoritmos de recorrido (`BFS`, `DFS`) y camino mínimo (`Dijkstra`).
- Construir controles de reproducción y panel inspector en `web/src/ui/`.

## Fase 4 — Algoritmos avanzados y layouts
- Agregar `A*`, `Bellman-Ford`, `Floyd-Warshall`, `Kruskal`, `Prim`, `Kahn`, `Tarjan`/`Kosaraju`.
- Implementar layouts automáticos (`force_directed`, `hierarchical`, `grid`).
- Añadir Undo/Redo en `crates/wasm/src/interaction/history.rs`.

## Fase 5 — Formatos externos y nuevas estructuras
- Importación/exportación de Graphviz DOT, matrices y listas de adyacencia.
- Incorporar visualización de árboles (BST/AVL/heap), listas enlazadas, pilas y colas.
- Agregar grafos de ejemplo en `examples/`.
