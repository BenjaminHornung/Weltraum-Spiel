#!/bin/sh
# threaded WASM: nightly-2026-11-01, flags come from thr-src/engine/hestia-core/.cargo/config.toml
set -e; export PATH=$PWD/tools/bin:$PATH
rustup toolchain install nightly-2026-11-01 --profile minimal -c rust-src -t wasm32-unknown-unknown
(cd thr-src/engine/hestia-core && CARGO_TARGET_DIR=$PWD/../../../tgt-thr cargo +nightly-2026-11-01 build --release --lib --target wasm32-unknown-unknown)
wasm-bindgen tgt-thr/wasm32-unknown-unknown/release/hestia_core.wasm --target web --no-typescript --out-dir out/threaded
