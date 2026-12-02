# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: harte-grenzen.spec.ts >> Halle · Explosion über den Produktbutton
- Location: tests\engine-v2\harte-grenzen.spec.ts:557:3

# Error details

```
TimeoutError: page.waitForFunction: Timeout 10000ms exceeded.
```

# Page snapshot

```yaml
- main [ref=e2]:
  - generic "Halle" [active] [ref=e3]
  - generic [ref=e4]:
    - heading "Halle" [level=1] [ref=e5]
    - button "Explosion auslösen" [disabled] [ref=e6] [cursor=pointer]
    - paragraph [ref=e7]: WASD bewegen · Leertaste / Umschalt Höhe · Rechts ziehen dreht · X löst die Explosion aus
```

# Test source

```ts
  527 |       probe.frames.some(frame => frame.step > 0 && frame.gpu));
  528 |   }, cityRestSteps, { timeout: 120_000 });
  529 |   const result = await page.evaluate(step => {
  530 |     const probe = window.__engineV2;
  531 |     const report = probe?.steps.find(sample => sample.report.step === step)?.report as CoreReport | undefined;
  532 |     return {
  533 |       adapter: probe?.adapter, core: probe?.core, fatal: probe?.fatal, replay: report?.replay,
  534 |       visible: document.visibilityState === "visible", crossOriginIsolated: self.crossOriginIsolated,
  535 |       hardwareConcurrency: navigator.hardwareConcurrency,
  536 |       gpuFrames: probe?.frames.filter(frame => frame.step > 0 && frame.gpu).length,
  537 |     };
  538 |   }, cityRestSteps);
  539 |   expect(result.fatal).toBeUndefined();
  540 |   expectRx7900Xtx(result.adapter);
  541 |   expect(result).toMatchObject({ visible: true, crossOriginIsolated: true, core: { requested: null } });
  542 |   expect(result.core?.reason).not.toBe("address");
  543 |   expect(result.gpuFrames).toBeGreaterThan(0);
  544 |   expect(result.hardwareConcurrency).toBeGreaterThan(0);
  545 |   const wasmVariant = `${result.core?.threads ? "threaded-" : ""}${result.core?.simd ? "simd" : "scalar"}`;
  546 |   const wasm = await readFile(join(preview, "engine-v2", wasmVariant, "hestia_core_bg.wasm"));
  547 |   const expectedWasmSha256 = createHash("sha256").update(wasm).digest("hex");
  548 |   await writeFile(join(out, "geraet.json"), JSON.stringify({
  549 |     ...result, wasmVariant, expectedWasmSha256, chrome: browser.version(), route: page.url(),
  550 |   }, null, 2) + "\n", { flag: "wx" });
  551 |   await writeFile(join(out, "geraet.png"), await page.screenshot(), { flag: "wx" });
  552 |   expect(result.replay).toMatchObject({ endStep: cityRestSteps, wasmSha256: expectedWasmSha256,
  553 |     threads: result.core?.threads, simd: result.core?.simd });
  554 | });
  555 | 
  556 | if (profile === "halle-ui") for (const blast of [true, false]) {
  557 |   test(blast ? "Halle · Explosion über den Produktbutton" : "Halle · Kontrolle ohne Eingriff", async ({ page, browser }) => {
  558 |     if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
  559 |     const folder = join(out, blast ? "sprengung" : "kontrolle");
  560 |     const begin = new Date().toISOString();
  561 |     await mkdir(folder, { recursive: false });
  562 |     await page.addInitScript(() => {
  563 |       const membership: unknown[] = [];
  564 |       Reflect.set(window, "__hallMembership", membership);
  565 |       const Original = window.Worker;
  566 |       window.Worker = class extends Original {
  567 |         constructor(url: string | URL, options?: WorkerOptions) {
  568 |           super(url, options);
  569 |           if (!String(url).includes("simulation.worker")) return;
  570 |           Reflect.set(window, "__hallCapture", () => this.postMessage({ type: "capture-replay" }));
  571 |           this.addEventListener("message", ({ data }: MessageEvent<WorkerUpdate>) => {
  572 |             if (data.type !== "step") return;
  573 |             const { bodyIds, bodyOrigins, bodyOffsets, bodyCells, removedIds, blockKeys } = data.changes;
  574 |             const { ids, poses, sleeping } = data.states;
  575 |             membership.push({
  576 |               step: data.report.step, terrainBlocks: Array.from(blockKeys), removed: Array.from(removedIds),
  577 |               bodies: Array.from(bodyIds, (id, index) => ({
  578 |                 id, origin: Array.from(bodyOrigins.subarray(index * 3, index * 3 + 3)),
  579 |                 members: Array.from(bodyCells.subarray(bodyOffsets[index] * 3, bodyOffsets[index + 1] * 3)),
  580 |               })),
  581 |               stateIds: Array.from(ids), poses: Array.from(poses), sleeping: Array.from(sleeping),
  582 |             });
  583 |           });
  584 |         }
  585 |       };
  586 |     });
  587 |     await page.goto("/?engineV2=einsturz&bauwerk=halle&measure=1&simd=1&kernThreads=0");
  588 |     await page.bringToFront();
  589 |     const button = page.getByRole("button", { name: "Explosion auslösen" });
  590 |     await expect(button).toBeEnabled({ timeout: 60_000 });
  591 |     await page.waitForFunction(() => window.__engineV2?.frames.some(frame => frame.gpu && frame.step > 0),
  592 |       undefined, { timeout: 30_000 });
  593 |     const pictures: { name: string; before: number | undefined; after: number | undefined; marker?: number }[] = [];
  594 |     async function picture(name: string, marker?: number) {
  595 |       const shown = () => page.evaluate(() => window.__engineV2?.frames.findLast(frame => frame.completedAt)?.step);
  596 |       const before = await shown();
  597 |       await writeFile(join(folder, `${name}.png`), await page.screenshot(), { flag: "wx" });
  598 |       pictures.push({ name, before, after: await shown(), marker });
  599 |     }
  600 |     await picture("vorher");
  601 |     if (blast) {
  602 |       await button.click();
  603 |       for (const mark of ["release", "impact"] as const) {
  604 |         const handle = await page.waitForFunction(mark => {
  605 |           const probe = window.__engineV2!;
  606 |           if (probe.fatal) throw new Error(probe.fatal);
  607 |           const step = probe.steps.find(({ report }) => mark === "release" ? report.releasedBodies > 0
  608 |             : report.impactBodyFragments > 0 || report.pendingImpactCells > 0)?.report.step;
  609 |           return step && probe.frames.some(frame => frame.gpu && frame.step >= step) ? step
  610 |             : (probe.steps.at(-1)?.report.step ?? 0) >= 240 ? -1 : false;
  611 |         }, mark, { polling: 20, timeout: 25_000 });
  612 |         const marker = Number(await handle.jsonValue());
  613 |         await picture(mark === "release" ? "freigabe" : "aufprall", marker);
  614 |       }
  615 |     }
  616 |     const target = blast ? 3600 : 300;
  617 |     await page.waitForFunction(target => {
  618 |       const probe = window.__engineV2!;
  619 |       if (probe.fatal) throw new Error(probe.fatal);
  620 |       return (probe.steps.at(-1)?.report.step ?? 0) >= target;
  621 |     }, target, { timeout: 160_000 });
  622 |     const after = await page.evaluate(() => {
  623 |       const step = window.__engineV2!.steps.at(-1)!.report.step;
  624 |       (Reflect.get(window, "__hallCapture") as () => void)();
  625 |       return step;
  626 |     });
> 627 |     await page.waitForFunction(after => window.__engineV2?.steps.some(({ report }) => report.step > after && report.stateHash),
      |                ^ TimeoutError: page.waitForFunction: Timeout 10000ms exceeded.
  628 |       after, { timeout: 10_000 });
  629 |     await picture("ende");
  630 |     const data = await page.evaluate(after => {
  631 |       const { steps, frames, inputs, fatal, core, adapter, timeScale } = window.__engineV2!;
  632 |       const last = steps.find(({ report }) => report.step > after && report.stateHash)!.report as CoreReport;
  633 |       const membership = Reflect.get(window, "__hallMembership") as { step: number }[];
  634 |       return { inputs, fatal, core, adapter, endReplay: last.replay, steps: steps.slice(0, last.step),
  635 |         membership: membership.slice(0, last.step), frames: frames.filter(frame => frame.gpu && frame.step <= last.step),
  636 |         timeScale, visible: document.visibilityState === "visible" };
  637 |     }, after);
  638 |     const { steps, membership, frames, timeScale, ...start } = data;
  639 |     await writeFile(join(folder, "lauf.json"), JSON.stringify({
  640 |       ...start, begin, finishedAt: new Date().toISOString(), pictures, route: page.url(), chrome: browser.version(),
  641 |     }, null, 2) + "\n", { flag: "wx" });
  642 |     await writeFile(join(folder, "schritte.json.gz"), gzipSync(JSON.stringify({ steps, membership, frames, timeScale })), { flag: "wx" });
  643 |     expectRx7900Xtx(start.adapter);
  644 |     expect(start).toMatchObject({ visible: true, core: { simd: true, threads: 0, reason: "address" } });
  645 |     expect(start.endReplay?.wasmSha256).toBe(process.env.HESTIA_LIMITS_EXPECTED_WASM_SHA256);
  646 |     expect(start.inputs.map(input => input.kind)).toEqual(blast ? ["structure-blast"] : []);
  647 |     expect(start.endReplay?.commands.map(({ kind }) => kind)).toEqual(blast ? ["structure-blast"] : []);
  648 |     expect(membership.length).toBe(steps.length);
  649 |     expect(frames.length).toBeGreaterThan(0);
  650 |     expect(steps.at(-1)?.report.step).toBeGreaterThanOrEqual(target);
  651 |   });
  652 | }
  653 | 
```