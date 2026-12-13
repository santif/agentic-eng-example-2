#!/usr/bin/env bash
set -euo pipefail
cd apps/spa
cargo build --release --locked --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir dist target/wasm32-unknown-unknown/release/ronda-web.wasm
cp index.html app.css dist/
cp ../../kit/ui/style.css dist/ui.css
