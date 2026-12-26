# Task shortcuts for development (requires `just`: https://github.com/casey/just)
# On Windows, you can run the commands directly from README.md if you don't use `just`.

default:
    @just --list

# Build the WASM module in development mode into web/src/pkg
build-wasm-dev:
    wasm-pack build crates/wasm --target web --dev --out-dir ../../web/src/pkg

# Build the WASM module in release mode into web/src/pkg
build-wasm:
    wasm-pack build crates/wasm --target web --release --out-dir ../../web/src/pkg

# Install frontend dependencies
[working-directory: 'web']
web-install:
    npm install

# Start the frontend development server
web-dev:
    npm --prefix web run dev

# Build the frontend for production
web-build:
    npm --prefix web run build

# Run Rust tests (core crate)
test:
    cargo test -p graph-studio-core

# Check formatting and lints across the workspace
check:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings

# Clean generated artifacts
clean:
    cargo clean
    rm -rf web/src/pkg web/dist
