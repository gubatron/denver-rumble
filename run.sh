#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --locked --release -p rumble-client --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir web/pkg --out-name rumble target/wasm32-unknown-unknown/release/rumble_client.wasm
exec cargo run --locked --release -p rumble-server
