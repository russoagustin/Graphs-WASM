# Atajos de tareas para desarrollo (requiere `just`: https://github.com/casey/just)
# En Windows puedes ejecutar los comandos directamente desde README.md si no usas `just`.

default:
    @just --list

# Compila el módulo WASM en modo desarrollo hacia web/src/pkg
build-wasm-dev:
    wasm-pack build crates/wasm --target web --dev --out-dir ../../web/src/pkg

# Compila el módulo WASM en modo release hacia web/src/pkg
build-wasm:
    wasm-pack build crates/wasm --target web --release --out-dir ../../web/src/pkg

# Instala dependencias del frontend
[working-directory: 'web']
web-install:
    npm install

# Inicia el servidor de desarrollo del frontend
web-dev:
    npm --prefix web run dev

# Compila el frontend para producción
web-build:
    npm --prefix web run build

# Ejecuta tests de Rust (crate core)
test:
    cargo test -p graph-studio-core

# Verifica formato y lints en todo el workspace
check:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings

# Limpia artefactos generados
clean:
    cargo clean
    rm -rf web/src/pkg web/dist
