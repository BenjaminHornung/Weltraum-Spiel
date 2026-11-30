# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: sprengplatz.spec.ts >> Messfall halle
- Location: tests\engine-v2\sprengplatz.spec.ts:113:1

# Error details

```
Error: Worker CPU slowdown 2.2085308056018556 outside 2.0 ± 10%: {"normal":[21.100000001490116,20.69999999552965,20.700000002980232,22.19999999552965,22.30000000447035,20.69999999552965,22.600000001490116],"slowed":[46.20000000298023,47.600000001490116,48.100000001490116,44.100000001490116,46.600000001490116,49.69999999552965,46.100000001490116]}
```

# Page snapshot

```yaml
- main [ref=e2]:
  - generic "Halle" [active] [ref=e3]
  - generic [ref=e4]:
    - heading "Halle" [level=1] [ref=e5]
    - button "Explosion auslösen" [ref=e6] [cursor=pointer]
    - paragraph [ref=e7]: WASD bewegen · Leertaste / Umschalt Höhe · Rechts ziehen dreht · X löst die Explosion aus
```

# Test source

```ts
  1   | import { spawn } from "node:child_process";
  2   | import { randomUUID } from "node:crypto";
  3   | import { writeFile } from "node:fs/promises";
  4   | import { fileURLToPath } from "node:url";
  5   | import { test, type Browser, type Page, type Worker as BrowserWorker } from "@playwright/test";
  6   | 
  7   | // Keep the real simulation worker idle until its CPU allowance has been verified.
  8   | export async function prepareHalfCpuWorker(page: Page, browser: Browser) {
  9   |   const evidencePath = test.info().outputPath("worker-cpu.json");
  10  |   await page.addInitScript(() => {
  11  |     const send = Worker.prototype.postMessage;
  12  |     Worker.prototype.postMessage = function (this: Worker,
  13  |       ...args: [message: unknown, transferOrOptions?: Transferable[] | StructuredSerializeOptions]) {
  14  |       const command = args[0] as { type?: string; wasmUrl?: string } | null;
  15  |       if (command?.type === "start" && command.wasmUrl) {
  16  |         Reflect.set(window, "__releaseMeasuredWorker", () => Reflect.apply(send, this, args));
  17  |         return;
  18  |       }
  19  |       Reflect.apply(send, this, args);
  20  |     };
  21  |   });
  22  |   const target = page.waitForEvent("worker", { predicate: worker => /\/simulation\.worker-[^/]+\.js(?:\?|$)/.test(worker.url()) });
  23  |   async function start() {
  24  |     const worker = await target;
  25  |     const { pid, tid } = await workerThread(browser, worker);
  26  |     const normal = await probe(worker);
  27  |     const controller = await slowThread(page, pid, tid);
  28  |     const slowed = await probe(worker);
  29  |     const initial = { method: "Windows 1 ms run / 1 ms suspend on the simulation worker thread", rate: 2,
  30  |       pid, tid, worker: worker.url(), startNormalMs: normal, startSlowedMs: slowed };
  31  |     await writeFile(evidencePath, JSON.stringify(initial, null, 2));
  32  |     const startRatio = verifyRatio(normal, slowed);
  33  |     await page.waitForFunction(() => typeof Reflect.get(window, "__releaseMeasuredWorker") === "function");
  34  |     await page.evaluate(() => Reflect.get(window, "__releaseMeasuredWorker")());
  35  |     return { worker, controller, initial, startRatio };
  36  |   }
  37  |   return {
  38  |     start,
  39  |     async finish({ worker, controller, initial, startRatio }: Awaited<ReturnType<typeof start>>) {
  40  |       const endSlowed = await probe(worker);
  41  |       await controller.stop();
  42  |       const endNormal = await probe(worker);
  43  |       const full = { ...initial, startRatio, endNormalMs: endNormal, endSlowedMs: endSlowed };
  44  |       await writeFile(evidencePath, JSON.stringify(full, null, 2));
  45  |       const endRatio = verifyRatio(endNormal, endSlowed);
  46  |       const evidence = { ...full, endRatio, verified: true };
  47  |       await writeFile(evidencePath, JSON.stringify(evidence, null, 2));
  48  |       return evidence;
  49  |     },
  50  |   };
  51  | }
  52  | 
  53  | async function workerThread(browser: Browser, worker: BrowserWorker) {
  54  |   const cdp = await browser.newBrowserCDPSession();
  55  |   const marker = "hestia-worker-" + randomUUID();
  56  |   let found: { pid: number; tid: number } | undefined;
  57  |   cdp.on("Tracing.dataCollected", ({ value }) => {
  58  |     for (const event of value) {
  59  |       if (event.name === marker) found = { pid: Number(event.pid), tid: Number(event.tid) };
  60  |     }
  61  |   });
  62  |   try {
  63  |     await cdp.send("Tracing.start", { categories: "blink.user_timing", transferMode: "ReportEvents" });
  64  |     await worker.evaluate(name => performance.mark(name), marker);
  65  |     const complete = new Promise<void>(resolve => cdp.once("Tracing.tracingComplete", () => resolve()));
  66  |     await cdp.send("Tracing.end");
  67  |     await complete;
  68  |     if (!found || !(found.pid > 0 && found.tid > 0)) throw new Error("Simulation worker thread missing from Chrome trace");
  69  |     return found;
  70  |   } finally {
  71  |     await cdp.detach();
  72  |   }
  73  | }
  74  | 
  75  | // Measure a fixed amount of arithmetic with the worker's real wall clock. Return the checksum
  76  | // to keep the loop observable and discard two warm-up samples before comparing medians.
  77  | async function probe(worker: BrowserWorker) {
  78  |   return worker.evaluate(() => {
  79  |     let checksum = 0;
  80  |     const samples = [];
  81  |     for (let sample = 0; sample < 9; sample++) {
  82  |       const start = performance.now();
  83  |       let x = 1;
  84  |       for (let i = 0; i < 24_000_000; i++) x = (Math.imul(x, 1664525) + 1013904223) | 0;
  85  |       const elapsed = performance.now() - start;
  86  |       if (sample >= 2) samples.push(elapsed);
  87  |       checksum ^= x;
  88  |     }
  89  |     if (!checksum) throw new Error("Invalid CPU probe checksum");
  90  |     return samples;
  91  |   });
  92  | }
  93  | 
  94  | function verifyRatio(normal: number[], slowed: number[]) {
  95  |   const median = (values: number[]) => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)];
  96  |   const ratio = median(slowed) / median(normal);
> 97  |   if (!(ratio >= 1.8 && ratio <= 2.2)) throw new Error(`Worker CPU slowdown ${ratio} outside 2.0 ± 10%: ${JSON.stringify({ normal, slowed })}`);
      |                                              ^ Error: Worker CPU slowdown 2.2085308056018556 outside 2.0 ± 10%: {"normal":[21.100000001490116,20.69999999552965,20.700000002980232,22.19999999552965,22.30000000447035,20.69999999552965,22.600000001490116],"slowed":[46.20000000298023,47.600000001490116,48.100000001490116,44.100000001490116,46.600000001490116,49.69999999552965,46.100000001490116]}
  98  |   return ratio;
  99  | }
  100 | 
  101 | async function slowThread(page: Page, pid: number, tid: number) {
  102 |   const helper = fileURLToPath(new URL("half-cpu.ps1", import.meta.url));
  103 |   const child = spawn("C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe",
  104 |     ["-NoProfile", "-NonInteractive", "-File", helper, String(process.pid), String(pid), String(tid)], { windowsHide: true });
  105 |   let diagnostic = "";
  106 |   child.stderr.on("data", chunk => { diagnostic += chunk; });
  107 |   const closed = new Promise<number | null>((resolve, reject) => {
  108 |     child.once("error", reject);
  109 |     child.once("close", resolve);
  110 |   });
  111 |   const stop = () => { if (!child.stdin.destroyed) child.stdin.end(); };
  112 |   page.once("close", stop);
  113 |   const ready = new Promise<void>(resolve => {
  114 |     let log = "";
  115 |     child.stdout.on("data", chunk => { log += chunk; if (log.includes("RUNNING")) resolve(); });
  116 |   });
  117 |   await Promise.race([ready, closed.then(code => { throw new Error(`Thread limiter startup failed (${code}): ${diagnostic}`); })]);
  118 |   return { async stop() {
  119 |     stop();
  120 |     const code = await closed;
  121 |     if (code !== 0) throw new Error(`Thread limiter failed (${code}): ${diagnostic}`);
  122 |   } };
  123 | }
  124 | 
```