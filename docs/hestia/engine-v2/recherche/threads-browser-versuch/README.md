# Hestia core: serial vs threaded WASM (Rayon) in Chromium 158

Tools: rustc/cargo stable 1.97.0; `nightly-2026-11-01` (+rust-src, wasm32-unknown-unknown); wasm-bindgen-cli 0.2.130 (`setup-tools.sh`);
wasm-bindgen-rayon =1.3.0 (feature `no-bundler`), rayon 1.12.0 (resolved); Node 22; Playwright Chromium 158.0.8127.36 (headless, 4 vCPU).

## Trees
- `ser/` serial source copy, `par/` parallel-feature copy (unchanged), `thr-src/` = `par/` plus: Cargo.toml adds under wasm32 deps
  `wasm-bindgen-rayon = { version = "=1.3.0", features = ["no-bundler"] }` and `rayon = "1"`; `src/wasm.rs` adds `pub use wasm_bindgen_rayon::init_thread_pool;`; `.cargo/config.toml` below. (Cargo.lock regenerated, no --locked.)
- `thr-src/engine/hestia-core/.cargo/config.toml`:
```
[target.wasm32-unknown-unknown]
rustflags = ["-C","target-feature=+atomics,+bulk-memory,-simd128",
  "-C","link-args=--shared-memory --import-memory --max-memory=2147483648 --export=__heap_base --export=__wasm_init_tls --export=__tls_size --export=__tls_align --export=__tls_base"]
[unstable]
build-std = ["std","panic_abort"]
```
All builds: `-simd128` (scalar), release profile unchanged (lto fat, cgu 1), `--target web --no-typescript`.

## Reproduce
`./setup-tools.sh; ./build-serial.sh; ./build-threaded.sh; node node-driver.mjs out/serial 2; node drive.mjs` (writes results.json, ~10 min). Single run: `node smoke.mjs <coopcoep|dip|none> <serial|par-nothreads|threaded> <n>`.
Files: `server.mjs` (static server, header modes), `web/index.html`, `web/worker.mjs`, `barrage.mjs` (same scenario for every build), `drive.mjs`, `results.json`.
Barrage: seed 17845293, scene 2 (hall), default work limits, 1800 steps; step n: index=n-1, if index<1200 and index%10==0 a sphere i=index/10 at (28+9*(i%12), 37, 12+10*(i/12)), radius 5, impulse 2.0 (= native `hall-spheres probe`). 
Page runs a module Worker per run; worker loads glue, `init({module_or_path, memory})`, `await initThreadPool(n)`, runs barrage.
