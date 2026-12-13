#!/usr/bin/env sh
# Build the engine to WebAssembly and place it next to the page.
# Needs: rustup target add wasm32-unknown-unknown
set -e
cd "$(dirname "$0")/.."
cargo build -p knotwork-wasm --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/knotwork_wasm.wasm web/knotwork.wasm
echo "built web/knotwork.wasm; serve it with: python -m http.server -d web 8000"
