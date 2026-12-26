# Graph WASM Studio

Interactive graphical tool built with **Rust + WebAssembly** for creating, visualizing, and stepping through algorithms on data structures, with a primary focus on **graphs**.

> **Project status:** Initial scaffold (folder structure, configuration, and documentation only; no logic implemented yet).

---

## General Architecture

The project is organized as a **Cargo workspace** split into two crates plus a lightweight **Vite + TypeScript** web layer:

- `crates/core`: Pure Rust logic, independent of the browser (easy to test with `cargo test`).
- `crates/wasm`: Layer compiled to WebAssembly with `wasm-bindgen` and `web-sys`, responsible for the JS/TS bridge, `<canvas>` rendering, and graphical interaction.
- `web/`: Thin web interface (panels, toolbar, inspector, and playback controls) consuming the WASM package generated in `web/src/pkg/`.

See more details in [docs/architecture.md](docs/architecture.md) and the phased plan in [docs/roadmap.md](docs/roadmap.md).

---

## Folder Structure

```text
.
├── .github/
│   └── workflows/
│       └── ci.yml                 # CI pipeline (fmt, clippy, test, wasm + web build)
├── crates/
│   ├── core/                      # Pure Rust (no browser dependencies)
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── structures/        # Data structures
│   │   │   │   ├── mod.rs
│   │   │   │   ├── graph.rs       # Graphs (directed, undirected, weighted)
│   │   │   │   ├── tree.rs        # Trees (binary, BST, AVL, heap, n-ary)
│   │   │   │   ├── linked_list.rs # Linked lists
│   │   │   │   └── stack_queue.rs # Stack, queue, and priority queue
│   │   │   ├── algorithms/        # Visualizable algorithms
│   │   │   │   ├── mod.rs
│   │   │   │   ├── traits.rs      # Common algorithm contract
│   │   │   │   ├── traversal.rs   # BFS, DFS
│   │   │   │   ├── shortest_path.rs # Dijkstra, A*, Bellman-Ford, Floyd-Warshall
│   │   │   │   ├── mst.rs         # Kruskal, Prim
│   │   │   │   └── topological.rs # Kahn, Tarjan, Kosaraju
│   │   │   ├── execution/         # Traces and step-by-step playback
│   │   │   │   ├── mod.rs
│   │   │   │   ├── step.rs        # Atomic visualization events
│   │   │   │   ├── state.rs       # Snapshots for step forward/backward
│   │   │   │   └── runner.rs      # Execution control and timeline
│   │   │   ├── layout/            # Automatic node positioning
│   │   │   │   ├── mod.rs
│   │   │   │   ├── force_directed.rs # Force-directed layout
│   │   │   │   ├── hierarchical.rs   # Hierarchical layout (trees/DAGs)
│   │   │   │   └── grid.rs           # Circular / grid
│   │   │   └── io/                # Persistence and formats
│   │   │       ├── mod.rs
│   │   │       ├── serialization.rs # Versioned JSON schema
│   │   │       └── formats.rs       # DOT, adjacency matrix/list, CSV
│   │   └── tests/
│   │       ├── graph_tests.rs
│   │       └── algorithms_tests.rs
│   └── wasm/                      # Crate compiled to WebAssembly
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           ├── error.rs           # Error conversion to JsValue
│           ├── bindings/          # API exposed to JS/TS via wasm-bindgen
│           │   ├── mod.rs
│           │   ├── graph_api.rs
│           │   ├── engine_api.rs
│           │   └── renderer_api.rs
│           ├── renderer/          # Canvas 2D drawing engine
│           │   ├── mod.rs
│           │   ├── canvas.rs
│           │   ├── camera.rs      # Pan, zoom, and world <-> screen coordinates
│           │   ├── theme.rs       # Visual styles per state
│           │   └── hit_test.rs    # Pointer hit detection
│           └── interaction/       # User input and editing
│               ├── mod.rs
│               ├── controller.rs
│               ├── tools.rs       # Tools (select, node, edge, move, delete, pan)
│               └── history.rs     # Undo / Redo
├── web/                           # Vite + TypeScript frontend
│   ├── index.html
│   ├── package.json
│   ├── tsconfig.json
│   ├── vite.config.ts
│   ├── public/
│   └── src/
│       ├── main.ts
│       ├── bridge/                # Communication with the WASM module
│       │   ├── wasm_loader.ts
│       │   ├── events.ts
│       │   └── types.ts
│       ├── ui/                    # Interface panels and controls
│       │   ├── toolbar.ts
│       │   ├── sidebar.ts
│       │   ├── inspector.ts
│       │   ├── playback_bar.ts
│       │   └── status_bar.ts
│       └── styles/
│           ├── main.css
│           ├── theme.css
│           ├── canvas.css
│           └── panels.css
├── docs/
│   ├── architecture.md            # Architecture diagrams and decisions
│   └── roadmap.md                 # Suggested implementation phases
├── examples/                      # Example graphs and test cases (JSON/DOT)
├── Cargo.toml                     # Workspace manifest
├── rust-toolchain.toml            # Stable toolchain + wasm32 target
├── rustfmt.toml                   # Rust formatting rules
├── clippy.toml                    # Clippy linting rules
├── justfile                       # Common development shortcuts
├── .editorconfig
├── .gitignore
├── LICENSE
└── README.md
```

---

## Prerequisites

- **Rust** (`rustup` with `stable` toolchain and `wasm32-unknown-unknown` target, configured in `rust-toolchain.toml`).
- **wasm-pack** to compile `crates/wasm` and generate JS/TS bindings:
  ```bash
  cargo install wasm-pack
  ```
- **Node.js** (`>= 20.19` or `>= 22.12`, required by Vite 8) and `npm`.
- *(Optional)* **just** to use the shortcuts defined in `justfile`.

---

## Getting Started

1. **Install frontend dependencies:**
   ```bash
   # Bash (Linux / macOS)
   (cd web && npm install)
   ```
   ```powershell
   # PowerShell (Windows)
   Push-Location web; npm install; Pop-Location
   ```

2. **Build the WebAssembly module in dev mode:**
   ```bash
   wasm-pack build crates/wasm --target web --dev --out-dir ../../web/src/pkg
   ```

3. **Start the web development server:**
   ```bash
   npm --prefix web run dev
   ```

4. **Run core Rust tests:**
   ```bash
   cargo test -p graph-studio-core
   ```

5. **Check formatting and lints:**
   ```bash
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   ```

### Production Build

```bash
wasm-pack build crates/wasm --target web --release --out-dir ../../web/src/pkg
npm --prefix web run build
```

---

## Shortcuts with `just`

If you have `just` installed:

| Command | Description |
| --- | --- |
| `just build-wasm-dev` | Builds `crates/wasm` in dev mode into `web/src/pkg` |
| `just build-wasm` | Builds `crates/wasm` optimized for production |
| `just web-install` | Installs dependencies in `web/` |
| `just web-dev` | Starts the local Vite dev server |
| `just web-build` | Type-checks and produces the production bundle |
| `just test` | Runs `cargo test -p graph-studio-core` |
| `just check` | Runs `rustfmt --check` and `clippy` across the workspace |
| `just clean` | Removes `target/`, `web/src/pkg/`, and `web/dist/` |

---

## Planned Features

- **Interactive graph editor:** create/edit/delete nodes and edges (directed, undirected, weighted), pan/zoom, multi-selection, and undo/redo.
- **Visualization and step-by-step execution:** play/pause controls, speed adjustment, step forward/backward, state highlighting, and inspection of auxiliary structures (queue, stack, distance table, DSU).
- **Graph algorithms:** BFS, DFS, Dijkstra, A*, Bellman-Ford, Floyd-Warshall, Kruskal, Prim, topological sort (Kahn), and strongly connected components (Tarjan/Kosaraju).
- **Other data structures:** trees (binary, BST, AVL, heap), linked lists, stacks, and queues.
- **Automatic layouts:** force-directed, hierarchical, circular, and grid.
- **Import and export:** versioned custom JSON, Graphviz DOT, and adjacency matrix/list.

---

## License

Distributed under the MIT license. See [LICENSE](LICENSE) for more information.
