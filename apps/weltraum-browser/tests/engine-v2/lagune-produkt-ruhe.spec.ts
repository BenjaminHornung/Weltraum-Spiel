import { expect, type Page } from "@playwright/test";
import { writeFile } from "node:fs/promises";
import { assertDarkCover, test } from "./covered-page";
import { armSceneFrameReadback, installSceneFrameReadback, readSceneFrameDifferences } from "./scene-frames";
import { expectRx7900Xtx } from "./rx-adapter";
import type { WorkerCommand } from "../../src/engine-v2/protocol";

declare global {
  interface Window {
    __stepLagoon?: () => void;
    __fixedWaterFrames?: number;
    __lagoonBeforePixels?: Uint8ClampedArray;
  }
}

// Same screen rectangles and channel comparison as the isolated temporal-rock probe.
const regions = { crop: [753,349,615,399], vegetation: [770,438,360,54], rock: [888,510,330,92],
  hole: [906,547,145,73], shore: [1073,616,140,38], water: [1120,700,140,28] };

async function readSeries(page: Page, saveBaseline = false) {
  await page.waitForFunction(() => window.__engineV2FrameReadback?.frames.length === 5);
  const regionData = await page.evaluate(({ regions, saveBaseline }) => {
    const { frames, size } = window.__engineV2FrameReadback!;
    if (size?.[0] !== 1920 || size[1] !== 1080) throw new Error("Expected 1920 × 1080 render target");
    const compare = (a: Uint8ClampedArray, b: Uint8ClampedArray) => Object.fromEntries(
      Object.entries(regions).map(([name,[x,y,w,h]]) => {
        let changed = 0, above8 = 0, max = 0;
        for (let row=y; row<y+h; row++) for (let col=x; col<x+w; col++) {
          const i = 4*(row*1920+col);
          const d = Math.max(...[0,1,2,3].map(c => Math.abs(a[i+c]-b[i+c])));
          if (d) changed++;
          if (d >= 8) above8++;
          max = Math.max(max, d);
        }
        return [name, { changed, above8, max }];
      }));
    if (saveBaseline) window.__lagoonBeforePixels = frames.at(-1)!.rgba;
    return { consecutive: frames.slice(1).map((frame,i) => compare(frames[i].rgba, frame.rgba)),
      fromIntact: saveBaseline ? null : compare(window.__lagoonBeforePixels!, frames.at(-1)!.rgba) };
  }, { regions, saveBaseline });
  return { ...regionData, full: await readSceneFrameDifferences(page) };
}

test("Lagune Produkt-RAF mit festem Wasser und gehaltenem Kernschritt", async ({ page, browser }, testInfo) => {
  test.skip(process.env.HESTIA_V2_DARK_COVER !== "1" || process.env.HESTIA_V2_GPU !== "rx", "Covered RX measurement");
  await installSceneFrameReadback(page);
  await page.addInitScript(() => {
    const post = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function(this: Worker, ...args: [unknown, (Transferable[] | StructuredSerializeOptions)?]) {
      const command = args[0] as WorkerCommand;
      if (command?.type === "start" && command.measure && command.wasmUrl) {
        args[0] = { ...command, manualSteps: true };
        window.__stepLagoon = () => this.postMessage({ type: "advance-step" } satisfies WorkerCommand);
      }
      return Reflect.apply(post, this, args);
    };
    const write = GPUQueue.prototype.writeBuffer;
    window.__fixedWaterFrames = 0;
    GPUQueue.prototype.writeBuffer = function(...args: Parameters<typeof write>) {
      const [buffer, offset, data] = args;
      if (buffer.size === 112 && (buffer.usage & GPUBufferUsage.UNIFORM) && offset === 0 &&
          data instanceof Float32Array && data.length === 28 && data[16] === 1920 && data[17] === 1080) {
        const fixed = data.slice();
        fixed[3] = 12;
        args[2] = fixed;
        window.__fixedWaterFrames!++;
      }
      return Reflect.apply(write, this, args);
    };
  });
  await page.goto("/?engineV2=lagune&measure=1&simd=1&qualitaet=2&gpu=rx&seed=17845293");
  await expect(page.locator(".sprengplatz")).toHaveAttribute("data-state", "ready", { timeout: 45_000 });
  await assertDarkCover(page);
  const adapter = await page.evaluate(() => window.__engineV2?.adapter);
  expectRx7900Xtx(adapter);
  await page.evaluate(() => window.__stepLagoon!());
  await page.waitForFunction(() => window.__engineV2?.frames.at(-1)?.step === 1);
  await armSceneFrameReadback(page, 1);
  const before = await readSeries(page, true);
  await page.getByLabel("Lagune", { exact: true }).click({ position: { x: 969, y: 584 } });
  let appliedStep;
  for (let step = 2; step < 62; step++) {
    await page.evaluate(() => window.__stepLagoon!());
    await page.waitForFunction(step => window.__engineV2!.fatal || window.__engineV2!.steps.at(-1)?.report.step === step, step);
    const finished = await page.evaluate(() => {
      const { fatal, steps } = window.__engineV2!;
      if (fatal) throw new Error(fatal);
      const report = steps.at(-1)!.report;
      return report.directRemovedCellsTotal > 0 && report.editsWaiting === 0 && report.editsInProgress === 0;
    });
    if (finished) { appliedStep = step; break; }
  }
  if (appliedStep === undefined) throw new Error("The lagoon sphere did not complete within 60 steps");
  await armSceneFrameReadback(page, appliedStep);
  const after = await readSeries(page);
  await armSceneFrameReadback(page, appliedStep);
  const late = await readSeries(page);
  await assertDarkCover(page);
  const product = await page.evaluate(() => {
    const probe = window.__engineV2!;
    const offered = probe.steps.find(s => s.edits.includes("sphere"));
    const applied = probe.steps.filter(s => s.report.removedCells > 0);
    return { visibility: document.visibilityState, fatal: probe.fatal, inputs: probe.inputs, step: offered?.report.step,
      application: { firstStep: applied[0]?.report.step, lastStep: applied.at(-1)?.report.step,
        completeStep: probe.steps.at(-1)?.report.step },
      removed: applied.at(-1)?.report.directRemovedCellsTotal,
      blocks: applied.reduce((sum, step) => sum + step.changes.blocks, 0), fixedWaterFrames: window.__fixedWaterFrames };
  });
  await writeFile(testInfo.outputPath("produkt-raf.json"), JSON.stringify({ browser: browser.version(), adapter, product,
    regions, fixedWaterSeconds: 12, before, after, late }, null, 2));
  expect(product.visibility).toBe("visible");
  expect(product.fatal).toBeUndefined();
  expect(product.inputs).toHaveLength(1);
  expect(product.inputs[0]).toMatchObject({ kind: "sphere", cell: [95,38,335] });
  expect(product.step).toBe(2);
  expect(product.removed).toBe(4935);
  expect(product.blocks).toBeGreaterThan(0);
  expect(product.fixedWaterFrames).toBeGreaterThanOrEqual(15);
  expect(late.fromIntact!.hole.changed).toBeGreaterThan(0);
  for (const [step, series] of [[1,before],[appliedStep,after],[appliedStep,late]] as const) {
    expect(series.full.frameSamples.every(frame => frame.step === step)).toBe(true);
  }
});
