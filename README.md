# Graph WASM Studio

Herramienta gráfica interactiva basada en **Rust + WebAssembly** para la creación, visualización y ejecución paso a paso de algoritmos sobre estructuras de datos, con enfoque principal en **grafos**.

> **Estado del proyecto:** Esqueleto inicial (solo estructura de carpetas, configuración y documentación; sin lógica implementada todavía).

---

## Arquitectura general

El proyecto está organizado como un **workspace de Cargo** separado en dos crates más una capa web ligera con **Vite + TypeScript**:

- `crates/core`: Lógica pura en Rust, independiente del navegador (fácil de probar con `cargo test`).
- `crates/wasm`: Capa compilada a WebAssembly con `wasm-bindgen` y `web-sys` encargada del puente JS/TS, el renderizado en `<canvas>` y la interacción gráfica.
- `web/`: Interfaz web delgada (paneles, barra de herramientas, inspector y controles de reproducción) que consume el paquete WASM generado en `web/src/pkg/`.

Más detalles en [docs/architecture.md](docs/architecture.md) y el plan por etapas en [docs/roadmap.md](docs/roadmap.md).

---

## Estructura de carpetas

```text
.
├── .github/
│   └── workflows/
│       └── ci.yml                 # Pipeline de CI (fmt, clippy, test, wasm + web build)
├── crates/
│   ├── core/                      # Rust puro (sin dependencias de navegador)
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── structures/        # Estructuras de datos
│   │   │   │   ├── mod.rs
│   │   │   │   ├── graph.rs       # Grafos (dirigidos, no dirigidos, ponderados)
│   │   │   │   ├── tree.rs        # Árboles (binario, BST, AVL, heap, n-ario)
│   │   │   │   ├── linked_list.rs # Listas enlazadas
│   │   │   │   └── stack_queue.rs # Pila, cola y cola de prioridad
│   │   │   ├── algorithms/        # Algoritmos visualizables
│   │   │   │   ├── mod.rs
│   │   │   │   ├── traits.rs      # Contrato común para algoritmos
│   │   │   │   ├── traversal.rs   # BFS, DFS
│   │   │   │   ├── shortest_path.rs # Dijkstra, A*, Bellman-Ford, Floyd-Warshall
│   │   │   │   ├── mst.rs         # Kruskal, Prim
│   │   │   │   └── topological.rs # Kahn, Tarjan, Kosaraju
│   │   │   ├── execution/         # Trazas y reproducción paso a paso
│   │   │   │   ├── mod.rs
│   │   │   │   ├── step.rs        # Eventos atómicos de visualización
│   │   │   │   ├── state.rs       # Snapshots para step forward/backward
│   │   │   │   └── runner.rs      # Control de ejecución y timeline
│   │   │   ├── layout/            # Distribución automática de nodos
│   │   │   │   ├── mod.rs
│   │   │   │   ├── force_directed.rs # Layout por fuerzas
│   │   │   │   ├── hierarchical.rs   # Layout jerárquico (árboles/DAGs)
│   │   │   │   └── grid.rs           # Circular / grilla
│   │   │   └── io/                # Persistencia y formatos
│   │   │       ├── mod.rs
│   │   │       ├── serialization.rs # Esquema JSON versionado
│   │   │       └── formats.rs       # DOT, matriz/lista de adyacencia, CSV
│   │   └── tests/
│   │       ├── graph_tests.rs
│   │       └── algorithms_tests.rs
│   └── wasm/                      # Crate compilado a WebAssembly
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           ├── error.rs           # Conversión de errores a JsValue
│           ├── bindings/          # API expuesta a JS/TS vía wasm-bindgen
│           │   ├── mod.rs
│           │   ├── graph_api.rs
│           │   ├── engine_api.rs
│           │   └── renderer_api.rs
│           ├── renderer/          # Motor de dibujo en Canvas 2D
│           │   ├── mod.rs
│           │   ├── canvas.rs
│           │   ├── camera.rs      # Pan, zoom y coordenadas mundo <-> pantalla
│           │   ├── theme.rs       # Estilos visuales por estado
│           │   └── hit_test.rs    # Detección de selección bajo el puntero
│           └── interaction/       # Entrada de usuario y edición
│               ├── mod.rs
│               ├── controller.rs
│               ├── tools.rs       # Herramientas (select, node, edge, move, delete, pan)
│               └── history.rs     # Undo / Redo
├── web/                           # Frontend Vite + TypeScript
│   ├── index.html
│   ├── package.json
│   ├── tsconfig.json
│   ├── vite.config.ts
│   ├── public/
│   └── src/
│       ├── main.ts
│       ├── bridge/                # Comunicación con el módulo WASM
│       │   ├── wasm_loader.ts
│       │   ├── events.ts
│       │   └── types.ts
│       ├── ui/                    # Paneles y controles de interfaz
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
│   ├── architecture.md            # Diagramas y decisiones de arquitectura
│   └── roadmap.md                 # Fases sugeridas de implementación
├── examples/                      # Grafos y casos de ejemplo (JSON/DOT)
├── Cargo.toml                     # Workspace manifest
├── rust-toolchain.toml            # Toolchain estable + target wasm32
├── rustfmt.toml                   # Formato de código Rust
├── clippy.toml                    # Reglas de linting Clippy
├── justfile                       # Comandos rápidos de desarrollo
├── .editorconfig
├── .gitignore
├── LICENSE
└── README.md
```

---

## Requisitos previos

- **Rust** (`rustup` con toolchain `stable` y target `wasm32-unknown-unknown`, configurado en `rust-toolchain.toml`).
- **wasm-pack** para compilar `crates/wasm` y generar los bindings JS/TS:
  ```bash
  cargo install wasm-pack
  ```
- **Node.js** (`>= 20.19` o `>= 22.12`, requerido por Vite 8) y `npm`.
- *(Opcional)* **just** para usar los atajos definidos en `justfile`.

---

## Primeros pasos (cuando empiece la implementación)

1. **Instalar dependencias del frontend:**
   ```bash
   # Bash (Linux / macOS)
   (cd web && npm install)
   ```
   ```powershell
   # PowerShell (Windows)
   Push-Location web; npm install; Pop-Location
   ```

2. **Compilar el módulo WebAssembly en modo desarrollo:**
   ```bash
   wasm-pack build crates/wasm --target web --dev --out-dir ../../web/src/pkg
   ```

3. **Iniciar el servidor de desarrollo web:**
   ```bash
   npm --prefix web run dev
   ```

4. **Ejecutar pruebas del núcleo en Rust:**
   ```bash
   cargo test -p graph-studio-core
   ```

5. **Verificar formato y lints:**
   ```bash
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   ```

### Compilación para producción

```bash
wasm-pack build crates/wasm --target web --release --out-dir ../../web/src/pkg
npm --prefix web run build
```

---

## Atajos con `just`

Si tienes `just` instalado:

| Comando | Descripción |
| --- | --- |
| `just build-wasm-dev` | Compila `crates/wasm` en modo dev hacia `web/src/pkg` |
| `just build-wasm` | Compila `crates/wasm` optimizado para producción |
| `just web-install` | Instala dependencias en `web/` |
| `just web-dev` | Levanta el servidor local de Vite |
| `just web-build` | Verifica tipos y genera el bundle de producción |
| `just test` | Ejecuta `cargo test -p graph-studio-core` |
| `just check` | Corre `rustfmt --check` y `clippy` en todo el workspace |
| `just clean` | Elimina `target/`, `web/src/pkg/` y `web/dist/` |

---

## Funcionalidades planificadas

- **Editor gráfico interactivo:** creación/edición/eliminación de nodos y aristas (dirigidas, no dirigidas, ponderadas), pan/zoom, selección múltiple y deshacer/rehacer.
- **Visualización y ejecución paso a paso:** controles play/pause, velocidad, avance/retroceso por paso, resaltado de estado e inspección de estructuras auxiliares (cola, pila, tabla de distancias, DSU).
- **Algoritmos de grafos:** BFS, DFS, Dijkstra, A*, Bellman-Ford, Floyd-Warshall, Kruskal, Prim, ordenamiento topológico (Kahn) y componentes fuertemente conexas (Tarjan/Kosaraju).
- **Otras estructuras de datos:** árboles (binario, BST, AVL, heap), listas enlazadas, pilas y colas.
- **Layouts automáticos:** dirigido por fuerzas, jerárquico, circular y grilla.
- **Importación y exportación:** JSON propio versionado, Graphviz DOT y matriz/lista de adyacencia.

---

## Licencia

Distribuido bajo la licencia MIT. Consulta [LICENSE](LICENSE) para más información.
