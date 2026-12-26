# Guía de configuración local (`LOCAL_SETUP.md`)

Paso a paso para preparar el entorno, compilar el módulo WebAssembly, levantar la interfaz web y ejecutar las pruebas unitarias de **Graph WASM Studio**.

> **Nota sobre el estado actual:** El repositorio es un esqueleto inicial sin lógica implementada. Los comandos de compilación, verificación y pruebas descritos aquí son los que aplican a la estructura configurada; mientras los archivos contengan solo stubs, `cargo test` ejecutará 0 pruebas y la web mostrará un `<div id="app"></div>` vacío.

---

## 1. Requisitos previos

Instala las siguientes herramientas antes de comenzar:

| Herramienta | Propósito | Versión recomendada |
| --- | --- | --- |
| **Rust (`rustup` + `cargo`)** | Compilar `crates/core` y `crates/wasm` | `stable` (gestionado por `rust-toolchain.toml`) |
| **Target `wasm32-unknown-unknown`** | Compilar Rust a WebAssembly | Incluido en `rust-toolchain.toml` |
| **`wasm-pack`** | Compilar el crate WASM y generar bindings JS/TS | Última estable |
| **Node.js + `npm`** | Ejecutar Vite y TypeScript en `web/` | Node.js `>= 20.19` o `>= 22.12` (requerido por Vite 8) |
| **`just`** *(opcional)* | Ejecutar atajos definidos en `justfile` | Última estable |

### Verificación rápida

Ejecuta en tu terminal (PowerShell en Windows, o bash/zsh en Linux/macOS):

```bash
rustc --version
cargo --version
rustup target list --installed
wasm-pack --version
node --version
npm --version
```

### Instalación de todos los requisitos

#### Opción A — PowerShell (Windows)

```powershell
# 1. Instalar Rust (rustup), Node.js LTS y just (opcional)
winget install --id Rustlang.Rustup --exact
winget install --id OpenJS.NodeJS.LTS --exact
winget install --id Casey.Just --exact   # opcional

# (Si necesitas el linker MSVC en Windows para compilar crates nativos)
# winget install --id Microsoft.VisualStudio.2022.BuildTools --exact

# 2. Cierra y vuelve a abrir PowerShell para que se actualice el PATH,
#    luego configura el toolchain, componentes y target de WebAssembly:
rustup toolchain install stable
rustup component add rustfmt clippy
rustup target add wasm32-unknown-unknown

# 3. Instalar wasm-pack (no está en el registro oficial de winget):
cargo install wasm-pack
# Alternativa rápida con npm (sin compilar):
# npm install -g wasm-pack
# O binario directo: https://github.com/wasm-bindgen/wasm-pack/releases

# 4. Instala las dependencias del frontend:
Push-Location web
npm install
Pop-Location
```

#### Opción B — Bash (Linux / macOS)

```bash
# 1. Instalar Rust (rustup) y cargar cargo en la sesión actual
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# 2. Configurar toolchain estable, componentes y target de WebAssembly
rustup toolchain install stable
rustup component add rustfmt clippy
rustup target add wasm32-unknown-unknown

# 3. Instalar wasm-pack
curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh

# 4. Instalar Node.js LTS (elige la opción según tu sistema)
#    macOS (Homebrew):
brew install node
#    Ubuntu / Debian (NodeSource LTS 20 o superior):
#    curl -fsSL https://deb.nodesource.com/setup_lts.x | sudo -E bash - && sudo apt-get install -y nodejs
#    Alternativa multiplataforma con nvm (https://github.com/nvm-sh/nvm):
#    nvm install --lts && nvm use --lts

# 5. Instalar `just` (opcional)
cargo install just

# 6. Instalar dependencias del frontend
(cd web && npm install)
```

> **Alternativa universal:** En Linux/macOS/Windows también puedes instalar `wasm-pack` con `cargo install wasm-pack` o `npm install -g wasm-pack`.

---

## 2. Configuración inicial del proyecto

Ubícate en la raíz del repositorio (donde está `Cargo.toml`) y ejecuta:

1. **Verificar que Cargo resuelve el workspace y toolchain correctamente:**
   ```bash
   cargo check --workspace
   ```
   *(Al existir `rust-toolchain.toml`, `rustup` seleccionará `stable` y se asegurará de tener `rustfmt`, `clippy` y `wasm32-unknown-unknown`.)*

2. **Instalar dependencias del frontend (`web/`):**
   ```powershell
   # PowerShell (Windows)
   Push-Location web; npm install; Pop-Location
   ```
   ```bash
   # Bash (Linux / macOS)
   (cd web && npm install)
   ```
   *(No uses `npm --prefix web install` porque en npm 10 falla con `ENOENT` buscando `package.json` en la raíz en lugar de `web/`.)*
   Esto creará `web/node_modules/` y `web/package-lock.json` (necesario luego si usas el flujo de CI en `.github/workflows/ci.yml`).

3. ***(Opcional)* Actualizar metadatos del proyecto:**
   Reemplaza los valores de ejemplo (`Tu Nombre`, `tu-email@ejemplo.com`, `tu-usuario`) en `Cargo.toml` y `LICENSE` antes de publicar o hacer commits iniciales.

---

## 3. Compilar el módulo WebAssembly

El frontend espera los artefactos generados por `wasm-pack` dentro de `web/src/pkg/` (ruta ignorada por Git en `.gitignore`).

### Modo desarrollo (compilación rápida + símbolos de depuración)

```bash
wasm-pack build crates/wasm --target web --dev --out-dir ../../web/src/pkg
```

### Modo producción (optimizado para tamaño con `opt-level = "s"` y `lto = true`)

```bash
wasm-pack build crates/wasm --target web --release --out-dir ../../web/src/pkg
```

> **Importante:** `--out-dir` es relativo al crate `crates/wasm`, por lo que `../../web/src/pkg` apunta a `<raíz>/web/src/pkg`.

Cada vez que modifiques código Rust en `crates/core` o `crates/wasm`, vuelve a ejecutar `wasm-pack build` para actualizar `web/src/pkg/`.

---

## 4. Levantar el proyecto en local

Con `web/src/pkg/` ya generado y las dependencias de `web/` instaladas:

### Servidor de desarrollo (Vite)

```bash
npm --prefix web run dev
```

Abre en el navegador la URL que muestre la terminal (por defecto `http://localhost:5173`).

### Compilar y previsualizar el build de producción

```bash
# 1. Verifica tipos TypeScript y genera web/dist/
npm --prefix web run build

# 2. Sirve localmente la carpeta web/dist/
npm --prefix web run preview
```

---

## 5. Ejecución de pruebas unitarias y de integración

### Pruebas de Rust (`graph-studio-core`)

`crates/core` es Rust puro (sin dependencias del navegador), por lo que las pruebas se ejecutan de forma nativa:

```bash
# Ejecutar todas las pruebas del núcleo (unitarias e integración)
cargo test -p graph-studio-core

# Mostrar salida de println!/dbg! durante las pruebas
cargo test -p graph-studio-core -- --nocapture

# Ejecutar solo un archivo de integración (por ej., graph_tests.rs o algorithms_tests.rs)
cargo test -p graph-studio-core --test graph_tests
cargo test -p graph-studio-core --test algorithms_tests

# Filtrar por nombre de prueba específica
cargo test -p graph-studio-core nombre_de_la_prueba
```

### Pruebas en todo el workspace

```bash
cargo test --workspace
```

### Pruebas del crate WASM en navegador *(futuro)*

Cuando se agregue `wasm-bindgen-test` a `[dev-dependencies]` en `crates/wasm/Cargo.toml`, podrás ejecutar pruebas en navegador headless con:

```bash
wasm-pack test --headless --firefox crates/wasm
# o con Chrome:
wasm-pack test --headless --chrome crates/wasm
```

### Verificación de tipos en el frontend (TypeScript)

```bash
npm --prefix web run typecheck
```

---

## 6. Formato, lints y checks recomendados

Antes de subir cambios, ejecuta los mismos controles configurados en `.github/workflows/ci.yml`:

```bash
# Revisar formato de código Rust (sin modificar archivos)
cargo fmt --all -- --check

# Aplicar formato automáticamente
cargo fmt --all

# Lints estrictos con Clippy
cargo clippy --workspace --all-targets -- -D warnings

# Verificación de compilación del workspace
cargo check --workspace

# Verificación de tipos TypeScript
npm --prefix web run typecheck
```

---

## 7. Atajos con `just` (opcional)

Si instalaste `just`, puedes ejecutar las tareas desde la raíz usando `justfile`:

```bash
just --list           # Lista todos los comandos disponibles
just web-install      # npm install dentro de web/
just build-wasm-dev   # wasm-pack build (dev) -> web/src/pkg
just build-wasm       # wasm-pack build (release) -> web/src/pkg
just web-dev          # npm --prefix web run dev
just web-build        # npm --prefix web run build
just test             # cargo test -p graph-studio-core
just check            # cargo fmt --check + cargo clippy
just clean            # Elimina target/, web/src/pkg y web/dist
```

---

## 8. Solución de problemas frecuentes

- **`error[E0463]: can't find crate for 'std'` al compilar para `wasm32`**
  - Instala el target faltante:
    ```bash
    rustup target add wasm32-unknown-unknown
    ```

- **`wasm-pack: command not found` (o no se reconoce el término en PowerShell)**
  - Asegúrate de que la carpeta de binarios de Cargo esté en tu `PATH` (`%USERPROFILE%\.cargo\bin` en Windows, `~/.cargo/bin` en Linux/macOS) y vuelve a abrir la terminal.

- **Vite no encuentra los imports de `@pkg/*` (`web/src/pkg`)**
  - `web/src/pkg/` no se versiona en Git. Ejecuta primero:
    ```bash
    wasm-pack build crates/wasm --target web --dev --out-dir ../../web/src/pkg
    ```

- **En Windows: `just clean` falla en PowerShell**
  - El comando `clean` de `justfile` usa `rm -rf`. Si no tienes Git Bash/WSL en el `PATH`, limpia manualmente desde PowerShell:
    ```powershell
    cargo clean
    Remove-Item -Recurse -Force web\src\pkg, web\dist -ErrorAction SilentlyContinue
    ```

- **Errores de compilación C/linker en Windows al instalar crates o `wasm-pack`**
  - Asegúrate de tener instaladas las **Build Tools for Visual Studio** con la carga de trabajo *Desktop development with C++*.
