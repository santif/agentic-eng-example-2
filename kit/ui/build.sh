#!/usr/bin/env bash
set -euo pipefail
cargo build --workspace --target wasm32-unknown-unknown --locked
wasm-bindgen --target web --out-dir pkg target/wasm32-unknown-unknown/debug/ui_catalog.wasm
wasm-bindgen --target web --out-dir dist target/wasm32-unknown-unknown/debug/ui-consumer.wasm
cp style.css dist/
cp consumer/index.html dist/
rustc --edition=2024 catalog/src/bin/generate.rs -o target/generate
target/generate
