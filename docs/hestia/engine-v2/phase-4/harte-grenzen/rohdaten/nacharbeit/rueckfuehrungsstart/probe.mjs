import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { Worker as NodeWorker } from "node:worker_threads";

const [mode, dist = "../Harte-Grenzen-Nacharbeit-Pilot/dist"] = process.argv.slice(2);
assert.ok(["cold", "eager", "warmed"].includes(mode));
assert.equal(process.execArgv.includes("--no-wasm-lazy-compilation"), mode === "eager");
const root = pathToFileURL(resolve(dist) + sep);
const original = new URL("../pilot-rx/F2/simd-6t-1.json", import.meta.url);
const replay = JSON.parse(await readFile(original, "utf8")).fixedReplay;
const city = await readFile(new URL("assets/city-block-1UhKpj2U.bin", root));
const bytes = await readFile(new URL("engine-v2/threaded-simd/hestia_core_bg.wasm", root));
const sha256 = input => createHash("sha256").update(input).digest("hex");
const wasmSha256 = sha256(bytes);
assert.equal(wasmSha256, replay.wasmSha256);

const started = performance.now();
const wasm = new WebAssembly.Module(bytes);
const compileMs = performance.now() - started;

const originalFetch = globalThis.fetch;
globalThis.fetch = async (...args) => typeof args[0] === "string" && args[0].startsWith("file:")
  ? new Response(await readFile(new URL(args[0]))) : originalFetch(...args);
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

const pkg = await import(new URL("engine-v2/threaded-simd/hestia_core.js", root));
await pkg.default({ module_or_path: wasm });
await pkg.initThreadPool(replay.threads);
assert.equal(workers.length, 6);

function probe(endStep) {
  const loader = pkg.WorldLoader.voxel_scene(BigInt(replay.seed), city);
  while (!loader.advance(6000)) {}
  const world = loader.finish();
  const { workBudgetMs, particleThreshold, activeLimit } = replay.workLimits;
  world.configure_work(workBudgetMs, particleThreshold, activeLimit);
  try {
    const reports = [];
    let cursor = 0;
    for (let step = 1; step <= endStep; step++) {
      const edit = replay.commands[cursor];
      if (edit?.step === step) {
        assert.equal(edit.kind, "sphere");
        world.submit_sphere(...edit.cell, edit.radius, edit.impulse);
        cursor++;
      }
      const report = JSON.parse(world.step());
      world.take_changes().free();
      if ([93, 94, 95, 97, 98, 248].includes(step)) {
        reports.push({
          step,
          retirement: report.workByKind.retirement,
          colliderBuild: report.workByKind.colliderBuild,
          stability: report.workByKind.stability,
          totalMs: report.totalMs,
          workUnits: report.workUnits,
          returnCommitDemandUnits: report.returnCommitDemandUnits,
          returnedBodies: report.returnedBodies,
        });
      }
    }
    const hash = world.state_hash();
    if (endStep === replay.endStep) assert.equal(hash, replay.stateHash);
    assert.equal(reports.find(r => r.step === 94).retirement.units, 495);
    assert.equal(reports.find(r => r.step === 95).returnedBodies, 4);
    return { endStep, hash, reports };
  } finally {
    world.free();
  }
}

try {
  const warmup = mode === "warmed" ? probe(98) : null;
  const measurement = probe(replay.endStep);
  const record = JSON.stringify({
    node: process.version, v8: process.versions.v8, wasmSha256, citySha256: sha256(city),
    threads: workers.length, mode, compileMs, warmup, measurement,
  }) + "\n";
  await new Promise((resolve, reject) => {
    process.stdout.write(record, error => error ? reject(error) : resolve());
  });
} finally {
  await Promise.all(workers.map(worker => worker.terminate()));
}
