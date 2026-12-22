#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --locked --release -p relay-client --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir web/pkg --out-name relay target/wasm32-unknown-unknown/release/relay_client.wasm
exec cargo run --locked --release -p relay-server
