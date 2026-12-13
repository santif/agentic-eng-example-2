#!/usr/bin/env bash
set -euo pipefail
profile=${UI_PROFILE:-release}
cargo build --locked --profile "$profile" --target wasm32-unknown-unknown -p ui-catalog --lib
cargo build --locked --profile "$profile" --target wasm32-unknown-unknown -p ui-consumer
if [[ $profile == dev ]]; then profile=debug; fi
wasm-bindgen --target web --out-dir pkg "target/wasm32-unknown-unknown/$profile/ui_catalog.wasm"
wasm-bindgen --target web --out-dir dist "target/wasm32-unknown-unknown/$profile/ui-consumer.wasm"
cp style.css dist/
cp consumer/index.html dist/
cargo run --locked -p ui-catalog --bin generate
