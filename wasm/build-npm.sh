#!/usr/bin/env bash
# Build the npm package content of wasm/js/: the WebAssembly module and the licence files.
# The copied files are git-ignored; a built .wasm is never committed.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
cp target/wasm32-unknown-unknown/release/ricemath_unitary_wasm.wasm wasm/js/ricemath_unitary_wasm.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "build-npm: wasm/js/ricemath_unitary_wasm.wasm $(wc -c < wasm/js/ricemath_unitary_wasm.wasm) bytes"
