# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: lagune-produkt-ruhe.spec.ts >> Lagune Produkt-RAF mit festem Wasser und gehaltenem Kernschritt
- Location: tests\engine-v2\lagune-produkt-ruhe.spec.ts:44:1

# Error details

```
Error: expect(received).toHaveLength(expected)

Expected length: 1
Received length: 0
Received array:  []
```

# Page snapshot

```yaml
- main [ref=e2]:
  - generic "Lagune" [active] [ref=e3]
  - generic [ref=e4]:
    - heading "Lagune" [level=1] [ref=e5]
    - button "Kugelexplosion" [ref=e6] [cursor=pointer]
    - paragraph [ref=e7]: WASD bewegen · Leertaste / Umschalt Höhe · Rechts ziehen dreht · X wechselt Modus · Linksklick ändert Gelände
    - status [ref=e8]: Stufe 2 · Ausgewogen
```

# Test source

```ts
  1   | import { expect, type Page } from "@playwright/test";
  2   | import { writeFile } from "node:fs/promises";
  3   | import { assertDarkCover, test } from "./covered-page";
  4   | import { armSceneFrameReadback, installSceneFrameReadback, readSceneFrameDifferences } from "./scene-frames";
  5   | import { expectRx7900Xtx } from "./rx-adapter";
  6   | import type { WorkerCommand } from "../../src/engine-v2/protocol";
  7   | 
  8   | declare global {
  9   |   interface Window {
  10  |     __stepLagoon?: () => void;
  11  |     __fixedWaterFrames?: number;
  12  |     __lagoonBeforePixels?: Uint8ClampedArray;
  13  |   }
  14  | }
  15  | 
  16  | // Same screen rectangles and channel comparison as the isolated temporal-rock probe.
  17  | const regions = { crop: [753,349,615,399], vegetation: [770,438,360,54], rock: [888,510,330,92],
  18  |   hole: [906,547,145,73], shore: [1073,616,140,38], water: [1120,700,140,28] };
  19  | 
  20  | async function readSeries(page: Page, saveBaseline = false) {
  21  |   await page.waitForFunction(() => window.__engineV2FrameReadback?.frames.length === 5);
  22  |   const regionData = await page.evaluate(({ regions, saveBaseline }) => {
  23  |     const { frames, size } = window.__engineV2FrameReadback!;
  24  |     if (size?.[0] !== 1920 || size[1] !== 1080) throw new Error("Expected 1920 × 1080 render target");
  25  |     const compare = (a: Uint8ClampedArray, b: Uint8ClampedArray) => Object.fromEntries(
  26  |       Object.entries(regions).map(([name,[x,y,w,h]]) => {
  27  |         let changed = 0, above8 = 0, max = 0;
  28  |         for (let row=y; row<y+h; row++) for (let col=x; col<x+w; col++) {
  29  |           const i = 4*(row*1920+col);
  30  |           const d = Math.max(...[0,1,2,3].map(c => Math.abs(a[i+c]-b[i+c])));
  31  |           if (d) changed++;
  32  |           if (d >= 8) above8++;
  33  |           max = Math.max(max, d);
  34  |         }
  35  |         return [name, { changed, above8, max }];
  36  |       }));
  37  |     if (saveBaseline) window.__lagoonBeforePixels = frames.at(-1)!.rgba;
  38  |     return { consecutive: frames.slice(1).map((frame,i) => compare(frames[i].rgba, frame.rgba)),
  39  |       fromIntact: saveBaseline ? null : compare(window.__lagoonBeforePixels!, frames.at(-1)!.rgba) };
  40  |   }, { regions, saveBaseline });
  41  |   return { ...regionData, full: await readSceneFrameDifferences(page) };
  42  | }
  43  | 
  44  | test("Lagune Produkt-RAF mit festem Wasser und gehaltenem Kernschritt", async ({ page, browser }, testInfo) => {
  45  |   test.skip(process.env.HESTIA_V2_DARK_COVER !== "1" || process.env.HESTIA_V2_GPU !== "rx", "Covered RX measurement");
  46  |   await installSceneFrameReadback(page);
  47  |   await page.addInitScript(() => {
  48  |     const post = Worker.prototype.postMessage;
  49  |     Worker.prototype.postMessage = function(this: Worker, ...args: [unknown, (Transferable[] | StructuredSerializeOptions)?]) {
  50  |       const command = args[0] as WorkerCommand;
  51  |       if (command?.type === "start" && command.measure && command.wasmUrl) {
  52  |         args[0] = { ...command, manualSteps: true };
  53  |         window.__stepLagoon = () => this.postMessage({ type: "advance-step" } satisfies WorkerCommand);
  54  |       }
  55  |       return Reflect.apply(post, this, args);
  56  |     };
  57  |     const write = GPUQueue.prototype.writeBuffer;
  58  |     window.__fixedWaterFrames = 0;
  59  |     GPUQueue.prototype.writeBuffer = function(...args: Parameters<typeof write>) {
  60  |       const [buffer, offset, data] = args;
  61  |       if (buffer.size === 112 && (buffer.usage & GPUBufferUsage.UNIFORM) && offset === 0 &&
  62  |           data instanceof Float32Array && data.length === 28 && data[16] === 1920 && data[17] === 1080) {
  63  |         const fixed = data.slice();
  64  |         fixed[3] = 12;
  65  |         args[2] = fixed;
  66  |         window.__fixedWaterFrames!++;
  67  |       }
  68  |       return Reflect.apply(write, this, args);
  69  |     };
  70  |   });
  71  |   await page.goto("/?engineV2=lagune&measure=1&simd=1&qualitaet=2&gpu=rx&seed=17845293");
  72  |   await expect(page.locator(".sprengplatz")).toHaveAttribute("data-state", "ready", { timeout: 45_000 });
  73  |   await assertDarkCover(page);
  74  |   const adapter = await page.evaluate(() => window.__engineV2?.adapter);
  75  |   expectRx7900Xtx(adapter);
  76  |   await page.evaluate(() => window.__stepLagoon!());
  77  |   await page.waitForFunction(() => window.__engineV2?.frames.at(-1)?.step === 1);
  78  |   await armSceneFrameReadback(page, 1);
  79  |   const before = await readSeries(page, true);
  80  |   await page.getByLabel("Lagune", { exact: true }).click({ position: { x: 969, y: 584 } });
  81  |   await armSceneFrameReadback(page, 2);
  82  |   await page.evaluate(() => window.__stepLagoon!());
  83  |   const after = await readSeries(page);
  84  |   await armSceneFrameReadback(page, 2);
  85  |   const late = await readSeries(page);
  86  |   await assertDarkCover(page);
  87  |   const product = await page.evaluate(() => {
  88  |     const probe = window.__engineV2!;
  89  |     const edit = probe.steps.find(s => s.edits.includes("sphere"));
  90  |     return { visibility: document.visibilityState, fatal: probe.fatal, inputs: probe.inputs, step: edit?.report.step,
  91  |       removed: edit?.report.removedCells, blocks: edit?.changes.blocks, fixedWaterFrames: window.__fixedWaterFrames };
  92  |   });
  93  |   await writeFile(testInfo.outputPath("produkt-raf.json"), JSON.stringify({ browser: browser.version(), adapter, product,
  94  |     regions, fixedWaterSeconds: 12, before, after, late }, null, 2));
  95  |   expect(product.visibility).toBe("visible");
  96  |   expect(product.fatal).toBeUndefined();
> 97  |   expect(product.inputs).toHaveLength(1);
      |                          ^ Error: expect(received).toHaveLength(expected)
  98  |   expect(product.inputs[0]).toMatchObject({ kind: "sphere", cell: [95,38,335] });
  99  |   expect(product.removed).toBeGreaterThan(0);
  100 |   expect(product.blocks).toBeGreaterThan(0);
  101 |   expect(product.fixedWaterFrames).toBeGreaterThanOrEqual(15);
  102 |   expect(late.fromIntact!.hole.changed).toBeGreaterThan(0);
  103 |   for (const [step, series] of [[1,before],[2,after],[2,late]] as const) {
  104 |     expect(series.full.frameSamples.every(frame => frame.step === step)).toBe(true);
  105 |   }
  106 | });
  107 | 
```