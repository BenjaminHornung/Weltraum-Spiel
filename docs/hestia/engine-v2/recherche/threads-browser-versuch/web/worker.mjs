import { runBarrage } from "/web/barrage.mjs";
self.onmessage = async ({ data: { build, threads } }) => {
  const r = { type: "done", build, threads, ok: false, stage: "start", workerCrossOriginIsolated: self.crossOriginIsolated };
  try {
    const dir = `/out/${build}/`;
    r.stage = "import-glue";
    const pkg = await import(dir + "hestia_core.js");
    r.stage = "init-wasm";
    let memory;
    if (build.startsWith("threaded")) memory = new WebAssembly.Memory({ initial: 19, maximum: 32768, shared: true }); // same limits wasm-bindgen derives from the module
    await pkg.default({ module_or_path: dir + "hestia_core_bg.wasm", memory });
    if (build.startsWith("threaded")) {
      r.stage = "initThreadPool";
      const t0 = performance.now();
      await pkg.initThreadPool(threads);
      r.poolInitMs = performance.now() - t0;
    }
    r.stage = "barrage";
    const memStart = memory?.buffer.byteLength;
    let peak = memStart ?? 0;
    const res = runBarrage(pkg.World);
    r.result = res;
    if (memory) { r.memInitialBytes = memStart; r.memFinalBytes = memory.buffer.byteLength; }
    r.ok = true; r.stage = "done";
  } catch (e) { r.error = String(e && e.stack || e); }
  postMessage(r);
};
