import { spawn } from "node:child_process";
import { randomUUID } from "node:crypto";
import { writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { test, type Browser, type Page, type Worker as BrowserWorker } from "@playwright/test";

// Keep the real simulation worker idle until its CPU allowance has been verified.
export async function prepareHalfCpuWorker(page: Page, browser: Browser) {
  const evidencePath = test.info().outputPath("worker-cpu.json");
  await page.addInitScript(() => {
    const send = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (this: Worker,
      ...args: [message: unknown, transferOrOptions?: Transferable[] | StructuredSerializeOptions]) {
      const command = args[0] as { type?: string; wasmUrl?: string } | null;
      if (command?.type === "start" && command.wasmUrl) {
        Reflect.set(window, "__releaseMeasuredWorker", () => Reflect.apply(send, this, args));
        return;
      }
      Reflect.apply(send, this, args);
    };
  });
  const target = page.waitForEvent("worker", { predicate: worker => /\/simulation\.worker-[^/]+\.js(?:\?|$)/.test(worker.url()) });
  async function start() {
    const worker = await target;
    const { pid, tid } = await workerThread(browser, worker);
    const normal = await probe(worker);
    const controller = await slowThread(page, pid, tid);
    const slowed = await probe(worker);
    const initial = { method: "Windows 1 ms run / 1 ms suspend on the simulation worker thread", rate: 2,
      pid, tid, worker: worker.url(), startNormalMs: normal, startSlowedMs: slowed };
    await writeFile(evidencePath, JSON.stringify(initial, null, 2));
    const startRatio = verifyRatio(normal, slowed);
    await page.waitForFunction(() => typeof Reflect.get(window, "__releaseMeasuredWorker") === "function");
    await page.evaluate(() => Reflect.get(window, "__releaseMeasuredWorker")());
    return { worker, controller, initial, startRatio };
  }
  return {
    start,
    async finish({ worker, controller, initial, startRatio }: Awaited<ReturnType<typeof start>>) {
      const endSlowed = await probe(worker);
      await controller.stop();
      const endNormal = await probe(worker);
      const full = { ...initial, startRatio, endNormalMs: endNormal, endSlowedMs: endSlowed };
      await writeFile(evidencePath, JSON.stringify(full, null, 2));
      const endRatio = verifyRatio(endNormal, endSlowed);
      const evidence = { ...full, endRatio, verified: true };
      await writeFile(evidencePath, JSON.stringify(evidence, null, 2));
      return evidence;
    },
  };
}

async function workerThread(browser: Browser, worker: BrowserWorker) {
  const cdp = await browser.newBrowserCDPSession();
  const marker = "hestia-worker-" + randomUUID();
  let found: { pid: number; tid: number } | undefined;
  cdp.on("Tracing.dataCollected", ({ value }) => {
    for (const event of value) {
      if (event.name === marker) found = { pid: Number(event.pid), tid: Number(event.tid) };
    }
  });
  try {
    await cdp.send("Tracing.start", { categories: "blink.user_timing", transferMode: "ReportEvents" });
    await worker.evaluate(name => performance.mark(name), marker);
    const complete = new Promise<void>(resolve => cdp.once("Tracing.tracingComplete", () => resolve()));
    await cdp.send("Tracing.end");
    await complete;
    if (!found || !(found.pid > 0 && found.tid > 0)) throw new Error("Simulation worker thread missing from Chrome trace");
    return found;
  } finally {
    await cdp.detach();
  }
}

// Measure a fixed amount of arithmetic with the worker's real wall clock. Return the checksum
// to keep the loop observable and discard two warm-up samples before comparing medians.
async function probe(worker: BrowserWorker) {
  return worker.evaluate(() => {
    let checksum = 0;
    const samples = [];
    for (let sample = 0; sample < 9; sample++) {
      const start = performance.now();
      let x = 1;
      for (let i = 0; i < 24_000_000; i++) x = (Math.imul(x, 1664525) + 1013904223) | 0;
      const elapsed = performance.now() - start;
      if (sample >= 2) samples.push(elapsed);
      checksum ^= x;
    }
    if (!checksum) throw new Error("Invalid CPU probe checksum");
    return samples;
  });
}

function verifyRatio(normal: number[], slowed: number[]) {
  const median = (values: number[]) => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)];
  const ratio = median(slowed) / median(normal);
  if (!(ratio >= 1.8 && ratio <= 2.2)) throw new Error(`Worker CPU slowdown ${ratio} outside 2.0 ± 10%: ${JSON.stringify({ normal, slowed })}`);
  return ratio;
}

async function slowThread(page: Page, pid: number, tid: number) {
  const helper = fileURLToPath(new URL("half-cpu.ps1", import.meta.url));
  const child = spawn("C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe",
    ["-NoProfile", "-NonInteractive", "-File", helper, String(process.pid), String(pid), String(tid)], { windowsHide: true });
  let diagnostic = "";
  child.stderr.on("data", chunk => { diagnostic += chunk; });
  const closed = new Promise<number | null>((resolve, reject) => {
    child.once("error", reject);
    child.once("close", resolve);
  });
  const stop = () => { if (!child.stdin.destroyed) child.stdin.end(); };
  page.once("close", stop);
  const ready = new Promise<void>(resolve => {
    let log = "";
    child.stdout.on("data", chunk => { log += chunk; if (log.includes("RUNNING")) resolve(); });
  });
  await Promise.race([ready, closed.then(code => { throw new Error(`Thread limiter startup failed (${code}): ${diagnostic}`); })]);
  return { async stop() {
    stop();
    const code = await closed;
    if (code !== 0) throw new Error(`Thread limiter failed (${code}): ${diagnostic}`);
  } };
}
