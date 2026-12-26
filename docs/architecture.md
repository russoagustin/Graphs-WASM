# Graph WASM Studio Architecture

This document describes the proposed separation of concerns for the tool.

## Layer Overview

```mermaid
flowchart LR
  subgraph Web["Frontend (web/ - Vite + TypeScript)"]
    UI["UI (toolbar, sidebar, inspector, playback)"]
    Bridge["Bridge (wasm_loader, events, types)"]
  end

  subgraph Wasm["WASM Layer (crates/wasm)"]
    Bindings["bindings/ (wasm-bindgen)"]
    Interaction["interaction/ (controller, tools, history)"]
    Renderer["renderer/ (canvas, camera, theme, hit_test)"]
  end

  subgraph Core["Pure Core (crates/core)"]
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

## Design Principles

1. **Browser-agnostic core (`crates/core`):**
   - Does not import `web-sys` or `wasm-bindgen`.
   - Allows running unit tests and benchmarks natively and quickly.
   - Algorithms do not mutate the canvas directly; they emit sequences of steps (`ExecutionStep`) that can be replayed forward and backward.

2. **Thin, typed WASM boundary (`crates/wasm`):**
   - Exposes a high-level API grouped by domain (`graph_api`, `engine_api`, `renderer_api`).
   - Encapsulates `<canvas>` rendering and camera/hit-testing math to avoid frequent JS <-> WASM call overhead per node.

3. **Lightweight declarative frontend (`web/`):**
   - Manages panels, forms, accessibility, global shortcuts, and playback controls.
   - Keeps its styles synchronized with `renderer/theme.rs` through shared color tokens.

## Algorithm Execution Flow

```mermaid
sequenceDiagram
  participant User as User (UI)
  participant Bridge as web/src/bridge
  participant API as crates/wasm/bindings
  participant Core as crates/core (algorithms + execution)
  participant Render as crates/wasm/renderer

  User->>Bridge: Select algorithm and parameters
  Bridge->>API: run_algorithm(id, params)
  API->>Core: Run algorithm on current structure
  Core-->>API: Full trace (steps + snapshots)
  API-->>Bridge: Metadata and total step count
  User->>Bridge: Play / Step Forward / Step Back
  Bridge->>API: step_to(index)
  API->>Core: Retrieve snapshot at index
  API->>Render: Redraw graph with visual state for step
  API-->>Bridge: Auxiliary state (queue/stack/distances/line)
```
