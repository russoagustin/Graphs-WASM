# Arquitectura de Graph WASM Studio

Este documento describe la separación de responsabilidades propuesta para la herramienta.

## Visión de capas

```mermaid
flowchart LR
  subgraph Web["Frontend (web/ - Vite + TypeScript)"]
    UI["UI (toolbar, sidebar, inspector, playback)"]
    Bridge["Bridge (wasm_loader, events, types)"]
  end

  subgraph Wasm["Capa WASM (crates/wasm)"]
    Bindings["bindings/ (wasm-bindgen)"]
    Interaction["interaction/ (controller, tools, history)"]
    Renderer["renderer/ (canvas, camera, theme, hit_test)"]
  end

  subgraph Core["Núcleo puro (crates/core)"]
    Structures["structures/ (graph, tree, list, stack/queue)"]
    Algorithms["algorithms/ (traversal, shortest_path, mst, topo)"]
    Execution["execution/ (step, state, runner)"]
    Layout["layout/ (force_directed, hierarchical, grid)"]
    IO["io/ (serialization, formats)"]
  end

  UI <--> Bridge
  Bridge <--> Bindings
  Bindings --> Interaction
  Bindings --> Renderer
  Bindings --> Core
  Interaction --> Renderer
  Interaction --> Structures
  Algorithms --> Structures
  Algorithms --> Execution
  Layout --> Structures
  IO --> Structures
```

## Principios de diseño

1. **Núcleo desacoplado del navegador (`crates/core`):**
   - No importa `web-sys` ni `wasm-bindgen`.
   - Permite ejecutar pruebas unitarias y benchmarks nativos rápidamente.
   - Los algoritmos no mutan directamente el lienzo; emiten secuencias de pasos (`ExecutionStep`) reproducibles hacia adelante y hacia atrás.

2. **Frontera WASM delgada y tipada (`crates/wasm`):**
   - Expone una API de alto nivel agrupada por dominio (`graph_api`, `engine_api`, `renderer_api`).
   - Encapsula el renderizado sobre `<canvas>` y la matemática de cámara/hit-testing para evitar overhead frecuente de llamadas JS <-> WASM por cada nodo.

3. **Frontend declarativo y ligero (`web/`):**
   - Gestiona paneles, formularios, accesibilidad, atajos globales y controles de reproducción.
   - Mantiene sus estilos sincronizados con `renderer/theme.rs` mediante tokens de color.

## Flujo de ejecución de un algoritmo

```mermaid
sequenceDiagram
  participant User as Usuario (UI)
  participant Bridge as web/src/bridge
  participant API as crates/wasm/bindings
  participant Core as crates/core (algorithms + execution)
  participant Render as crates/wasm/renderer

  User->>Bridge: Selecciona algoritmo y parámetros
  Bridge->>API: run_algorithm(id, params)
  API->>Core: Ejecuta algoritmo sobre la estructura actual
  Core-->>API: Traza completa (pasos + snapshots)
  API-->>Bridge: Metadatos y total de pasos
  User->>Bridge: Play / Step Forward / Step Back
  Bridge->>API: step_to(index)
  API->>Core: Recupera snapshot en index
  API->>Render: Redibuja grafo con estados visuales del paso
  API-->>Bridge: Estado auxiliar (cola/pila/distancias/línea)
```
