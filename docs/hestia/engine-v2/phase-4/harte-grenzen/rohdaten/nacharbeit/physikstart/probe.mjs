import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { Worker as NodeWorker } from "node:worker_threads";

const [mode, target, wasmDir = "apps/weltraum-browser/public/engine-v2/threaded-simd"] =
  process.argv.slice(2);
assert.ok(["cold", "static", "flight", "contact", "eager"].includes(mode));
assert.ok(["roof", "contact"].includes(target));
assert.equal(process.execArgv.includes("--no-wasm-lazy-compilation"), mode === "eager");
const root = pathToFileURL(resolve(wasmDir) + sep);
const bytes = await readFile(new URL("hestia_core_bg.wasm", root));
const wasmSha256 = createHash("sha256").update(bytes).digest("hex");
assert.equal(wasmSha256, "b1bd11d7e28c542a1e947d1af4c9c6570f90f353254764efe3112bfe51048396",
  "use the threaded SIMD WASM from 8b33c042");
const started = performance.now();
const wasm = new WebAssembly.Module(bytes);
const compileMs = performance.now() - started;

// Host the generated browser Rayon's six Workers in Node. The underlying
// WASM, shared memory and worker entry point are those of the product core.
const originalFetch = globalThis.fetch;
globalThis.fetch = async (...args) => {
  const [url] = args;
  return typeof url === "string" && url.startsWith("file:")
    ? new Response(await readFile(new URL(url)))
    : originalFetch(...args);
};
globalThis.self = new EventTarget();
const bootstrap = `
  import { parentPort } from "node:worker_threads";
  globalThis.self = new EventTarget();
  parentPort.once("message", async message => {
    const pkg = await import(message.mainJS);
    await pkg.default({ module_or_path: message.module, memory: message.memory });
    parentPort.postMessage({ type: "wasm_bindgen_worker_ready" });
    pkg.wbg_rayon_start_worker(message.receiver);
  });
`;
const workers = [];
globalThis.Worker = class extends EventTarget {
  constructor() {
    super();
    this.worker = new NodeWorker(new URL("data:text/javascript," + encodeURIComponent(bootstrap)),
      { execArgv: [] });
    workers.push(this.worker);
    this.worker.on("message", data => this.dispatchEvent(new MessageEvent("message", { data })));
    this.worker.on("error", error => {
      console.error(error);
      process.exit(1);
    });
  }
  postMessage(message) {
    this.worker.postMessage(message);
  }
};

const pkg = await import(new URL("hestia_core.js", root));
await pkg.default({ module_or_path: wasm });
await pkg.initThreadPool(6);
assert.equal(workers.length, 6);

function probe(name, limit) {
  const world = new pkg.World(17845293n, name === "flight" ? 1 : 2, 200);
  try {
    const timings = JSON.parse(world.construction_timings());
    if (name === "contact") world.submit_sphere(28, 37, 12, 5, 2);
    if (name === "roof") world.submit_structure_blast();
    const reports = [];
    for (let i = 0; i < limit; i++) {
      const report = JSON.parse(world.step());
      world.take_changes().free();
      if (report.releasedBodies || report.awakeContactPoints) {
        reports.push({
          step: report.step,
          physicsMs: report.physicsMs,
          totalMs: report.totalMs,
          awakeContactPoints: report.awakeContactPoints,
          activeBodiesBeforePhysics: report.activeBodiesBeforePhysics,
        });
      }
      if (reports.length === 3) break;
    }
    return { staticMs: timings.initialPhysicsMs, reports, hash: world.state_hash() };
  } finally {
    world.free();
  }
}

try {
  const warmup = mode === "cold" || mode === "eager" ? null : probe(mode, mode === "static" ? 12 : 3);
  if (mode === "static") assert.equal(warmup.reports.length, 0);
  if (mode === "flight") {
    assert.ok(warmup.reports.length > 0);
    assert.ok(warmup.reports.every(report =>
      report.activeBodiesBeforePhysics > 0 && report.awakeContactPoints === 0));
  }
  if (mode === "contact") assert.ok(warmup.reports[0].awakeContactPoints > 0);
  const measurement = probe(target, 160);
  assert.equal(measurement.reports[0].step, target === "roof" ? 82 : 2);
  assert.equal(measurement.hash, target === "roof" ? "18f8fe20c47d20cf" : "c2ce16cd8891f12a");
  const record = JSON.stringify({
    node: process.version, v8: process.versions.v8, wasmSha256, threads: workers.length,
    lazyCompilation: mode !== "eager", mode, target, compileMs, warmup, measurement,
  }) + "\n";
  await new Promise((resolve, reject) => {
    process.stdout.write(record, error => error ? reject(error) : resolve());
  });
} finally {
  await Promise.all(workers.map(worker => worker.terminate()));
}
