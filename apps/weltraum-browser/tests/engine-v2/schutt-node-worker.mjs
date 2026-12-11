import { readFile } from "node:fs/promises";
import { parentPort, Worker as NodeWorker, workerData } from "node:worker_threads";

const fetchWeb = globalThis.fetch;
globalThis.fetch = async (target, ...args) => String(target).startsWith("file:")
  ? new Response(await readFile(new URL(String(target)))) : fetchWeb(target, ...args);
globalThis.self = new EventTarget();
self.crossOriginIsolated = false;

const bootstrap = `
  import { parentPort } from "node:worker_threads";
  globalThis.self = new EventTarget();
  parentPort.once("message", async ({ mainJS, module, memory, receiver }) => {
    const pkg = await import(mainJS);
    await pkg.default({ module_or_path: module, memory });
    parentPort.postMessage({ type: "wasm_bindgen_worker_ready" });
    pkg.wbg_rayon_start_worker(receiver);
  });
`;
const workers = [];
globalThis.Worker = class extends EventTarget {
  constructor() {
    super();
    this.worker = new NodeWorker(new URL("data:text/javascript," + encodeURIComponent(bootstrap)), { execArgv: [] });
    workers.push(this.worker);
    this.worker.on("message", data => this.dispatchEvent(new MessageEvent("message", { data })));
    this.worker.on("error", error => { throw error; });
  }
  postMessage(message) { this.worker.postMessage(message); }
};

self.postMessage = result => parentPort.postMessage({ ...result, actualRayonWorkers: workers.length });
await import("./threads-evidence.worker.mjs");
try {
  await self.onmessage({ data: workerData });
} finally {
  await Promise.all(workers.map(worker => worker.terminate()));
}
