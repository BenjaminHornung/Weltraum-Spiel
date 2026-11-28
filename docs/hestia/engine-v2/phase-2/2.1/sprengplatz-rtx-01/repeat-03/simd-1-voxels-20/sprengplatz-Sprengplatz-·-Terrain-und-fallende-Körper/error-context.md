# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: sprengplatz.spec.ts >> Sprengplatz · Terrain und fallende Körper
- Location: tests\engine-v2\sprengplatz.spec.ts:66:1

# Error details

```
Error: expect(received).toBe(expected) // Object.is equality

Expected: true
Received: false
```

# Page snapshot

```yaml
- main [ref=e2]:
  - generic "Sprengplatz" [active] [ref=e3]
  - generic [ref=e4]:
    - heading "Sprengplatz" [level=1] [ref=e5]
    - button "Einzelschnitt (S)" [pressed] [ref=e6] [cursor=pointer]
    - paragraph [ref=e7]: WASD bewegen · Leertaste / Umschalt Höhe · Rechts ziehen dreht · X wechselt Modus · Linksklick ändert Gelände
```

# Test source

```ts
  26  |   return {
  27  |     x: Math.round(width / 2 + height / 2 * point.dot(view.right) / depth),
  28  |     y: Math.round(height / 2 - height / 2 * point.dot(view.up) / depth),
  29  |   };
  30  | }
  31  | 
  32  | async function ready(page: Page) {
  33  |   await page.goto(`/?${settings}`);
  34  |   await page.waitForFunction(() => document.querySelector(".sprengplatz[data-state=ready], .sprengplatz[data-state=error]"),
  35  |     undefined, { timeout: 35_000 });
  36  |   const fatal = await page.evaluate(() => window.__engineV2?.fatal);
  37  |   expect(fatal).toBeUndefined();
  38  |   await expect(page.getByRole("status")).toBeHidden();
  39  | }
  40  | 
  41  | async function changedPixels(page: Page, before: Buffer, after: Buffer, position: { x: number; y: number }) {
  42  |   return page.evaluate(async ({ images, position }) => {
  43  |     const size = 120;
  44  |     const canvas = document.createElement("canvas");
  45  |     canvas.width = canvas.height = size;
  46  |     const context = canvas.getContext("2d", { willReadFrequently: true })!;
  47  |     const pixels = await Promise.all(images.map(async src => {
  48  |       const img = new Image();
  49  |       img.src = `data:image/png;base64,${src}`;
  50  |       await img.decode();
  51  |       // Each read is synchronous with its draw, so both images can use the same scratch canvas.
  52  |       context.drawImage(img, Math.round(position.x) - size / 2, Math.round(position.y) - size / 2,
  53  |         size, size, 0, 0, size, size);
  54  |       return context.getImageData(0, 0, size, size).data;
  55  |     }));
  56  |     let changed = 0;
  57  |     for (let index = 0; index < pixels[0].length; index += 4) {
  58  |       const difference = Math.abs(pixels[0][index] - pixels[1][index]) +
  59  |         Math.abs(pixels[0][index + 1] - pixels[1][index + 1]) + Math.abs(pixels[0][index + 2] - pixels[1][index + 2]);
  60  |       if (difference > 24) changed++;
  61  |     }
  62  |     return changed;
  63  |   }, { images: [before.toString("base64"), after.toString("base64")], position });
  64  | }
  65  | 
  66  | test("Sprengplatz · Terrain und fallende Körper", async ({ page, browser }, testInfo) => {
  67  |   const refresh = await page.evaluate(async count => {
  68  |     if (document.hidden) throw new Error("Chrome page is not visible.");
  69  |     const stamps: number[] = [];
  70  |     while (stamps.length < count + 1) stamps.push(await new Promise(requestAnimationFrame));
  71  |     return stamps.slice(1).map((stamp, index) => stamp - stamps[index]);
  72  |   }, smoke ? 6 : 60);
  73  |   const runs: { kind: string; stationaryRefreshMs: number[]; measurements: EngineV2Measurement; changedPixels: number }[] = [];
  74  |   const adapters: { kind: string; adapter?: EngineV2Measurement["adapter"] }[] = [];
  75  |   for (const scenario of scenarios) {
  76  |     await ready(page);
  77  |     if (!smoke) {
  78  |       const adapter = await page.evaluate(() => window.__engineV2?.adapter);
  79  |       adapters.push({ kind: scenario.kind, adapter });
  80  |       await writeFile(testInfo.outputPath("adapter.json"), JSON.stringify(adapters, null, 2));
  81  |       expect(adapter?.vendor.toLowerCase()).toMatch(/^(nvidia|0x10de)$/);
  82  |       expect(adapter?.device.toLowerCase()).toBe("0x2db9");
  83  |       expect(adapter?.description).toMatch(/\bRTX PRO 500\b/i);
  84  |       expect(adapter?.isFallbackAdapter).toBe(false);
  85  |       expect(adapter?.timestampQuery).toBe(true);
  86  |     }
  87  |     const { width, height } = page.viewportSize()!;
  88  |     const position = clickPosition(scenario, width, height);
  89  |     const canvas = page.getByLabel("Sprengplatz", { exact: true });
  90  |     if (scenario.kind === "cut") {
  91  |       await page.keyboard.press("x");
  92  |       await expect(page.getByRole("button", { name: "Einzelschnitt (S)" })).toBeVisible();
  93  |     }
  94  |     const before = await page.screenshot({ path: testInfo.outputPath(`${scenario.kind}-before.png`) });
  95  |     const capturedAt = await page.evaluate(() => window.__engineV2!.frames.length);
  96  |     await page.waitForFunction(count => (window.__engineV2?.frames.length ?? 0) >= count, capturedAt + (smoke ? 3 : 30));
  97  |     await canvas.click({ position });
  98  |     const warmTail = smoke ? 12 : 180;
  99  |     await page.waitForFunction(({ kind, warmTail }) => {
  100 |       const probe = window.__engineV2!;
  101 |       const edit = probe.steps.find(sample => sample.edits.includes(kind));
  102 |       if (probe.fatal) throw new Error(probe.fatal);
  103 |       return edit && probe.steps.at(-1)!.report.step >= edit.report.step + warmTail &&
  104 |         probe.frames.some(frame => frame.step >= edit.report.step + warmTail && frame.completedAt !== undefined);
  105 |     }, { kind: scenario.kind, warmTail });
  106 |     const measurement = await page.evaluate(() => window.__engineV2!);
  107 |     const edit = measurement.steps.find(sample => sample.edits.includes(scenario.kind))!;
  108 |     const frame = measurement.frames.find(item => item.editSteps.includes(edit.report.step))!;
  109 |     expect(measurement.inputs).toHaveLength(1);
  110 |     expect(measurement.inputs[0]).toMatchObject({ kind: scenario.kind, cell: scenario.cell });
  111 |     expect(edit.report.removedCells).toBe(scenario.removed);
  112 |     expect(edit.report.newBodies).toBeGreaterThan(0);
  113 |     const movingSteps = new Set(measurement.steps.filter(({ report }) =>
  114 |       report.step >= edit.report.step && report.movingBodies > 0).map(({ report }) => report.step));
  115 |     expect(movingSteps.size).toBeGreaterThan(0);
  116 |     expect(frame.shown.find(sample => sample.step === edit.report.step)?.toDoneMs).toBeGreaterThanOrEqual(0);
  117 |     expect(frame.cpuIntervalMs).toBeGreaterThan(0);
  118 |     if (fps) {
  119 |       const frames = measurement.frames.slice(capturedAt);
  120 |       expect(frames.length).toBeGreaterThan(2);
  121 |       expect((frames.at(-1)!.animationAt - frames[0].animationAt) / (frames.length - 1)).toBeGreaterThanOrEqual(45);
  122 |     }
  123 |     expect(measurement.adapter?.isFallbackAdapter).toBe(false);
  124 |     if (measurement.adapter?.timestampQuery) {
  125 |       expect(measurement.frames.some(({ step, gpu }) => movingSteps.has(step) && gpu &&
> 126 |         gpu.rasterMs > 0 && gpu.halfLightMs > 0 && gpu.composeMs > 0)).toBe(true);
      |                                                                        ^ Error: expect(received).toBe(expected) // Object.is equality
  127 |     }
  128 |     const after = await page.screenshot({ path: testInfo.outputPath(`${scenario.kind}-after.png`) });
  129 |     const pixels = await changedPixels(page, before, after, position);
  130 |     expect(pixels).toBeGreaterThan(scenario.kind === "cut" ? 5 : 100);
  131 |     runs.push({ kind: scenario.kind, stationaryRefreshMs: refresh, measurements: measurement, changedPixels: pixels });
  132 |   }
  133 |   await writeFile(testInfo.outputPath("browser.json"), JSON.stringify({ browser: browser.version(), simd, shape, fps, runs }, null, 2));
  134 | });
  135 | 
  136 | test("Bisherige Startpfade und Messschalter", async ({ page }, testInfo) => {
  137 |   test.skip(!smoke, "Bestehende Routen gehören zum Funktions-Smoke.");
  138 |   await page.goto("/");
  139 |   await expect(page.locator("body")).toHaveAttribute("data-graphics-settings-ready", "true");
  140 |   await expect(page.locator("#debug-scene")).toBeVisible();
  141 |   await page.screenshot({ path: testInfo.outputPath("normal.png") });
  142 |   await page.goto("/?hestiaPrototype=1");
  143 |   await expect(page.locator("body")).toHaveAttribute("data-hestia-prototype-state", "Ready", { timeout: 30_000 });
  144 |   await page.screenshot({ path: testInfo.outputPath("hestia-prototype.png") });
  145 |   await page.goto("/?surfaceLab=1");
  146 |   await expect(page.locator("body")).toHaveAttribute("data-surface-lab-state", "Ready");
  147 |   await page.screenshot({ path: testInfo.outputPath("surface-lab.png") });
  148 |   await page.goto("/?engineV2=sprengplatz");
  149 |   await expect(page.locator(".sprengplatz")).toHaveAttribute("data-state", "ready", { timeout: 35_000 });
  150 |   expect(await page.evaluate(() => "__engineV2" in window)).toBe(false);
  151 | });
  152 | 
```