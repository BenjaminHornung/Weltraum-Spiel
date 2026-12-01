#!/bin/sh
# serial WASM (stable 1.97, no parallel feature) and parallel-feature-no-threads WASM (stable). Run from wasmthr/.
set -e; export PATH=$PWD/tools/bin:$PATH RUSTFLAGS='-C target-feature=-simd128'
(cd ser/engine/hestia-core && CARGO_TARGET_DIR=$PWD/../../../tgt-ser cargo build --locked --release --lib --target wasm32-unknown-unknown)
wasm-bindgen tgt-ser/wasm32-unknown-unknown/release/hestia_core.wasm --target web --no-typescript --out-dir out/serial
(cd par/engine/hestia-core && CARGO_TARGET_DIR=$PWD/../../../tgt-par cargo build --release --lib --target wasm32-unknown-unknown)
wasm-bindgen tgt-par/wasm32-unknown-unknown/release/hestia_core.wasm --target web --no-typescript --out-dir out/par-nothreads
