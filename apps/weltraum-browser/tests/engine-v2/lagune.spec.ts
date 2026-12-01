import { expect, test } from "@playwright/test";
import { writeFile } from "node:fs/promises";
import { Vector3 } from "three";
import { initialView } from "../../src/engine-v2/camera";
import { lagoonHeight } from "../../src/engine-v2/lagoonTerrain";
import { changedPixels } from "./changed-pixels";
import { expectRx7900Xtx } from "./rx-adapter";
import { locateEditInCompositorFrames, recordCompositorFrames, type CompositorFrame } from "./compositor-capture";

const gpu = process.env.HESTIA_V2_GPU === "rx" ? "rx" : process.env.HESTIA_V2_GPU === "arc" ? "arc" : "rtx";
const quality = gpu === "arc" ? 1 : 2;
const capture = process.env.HESTIA_V2_LAGOON === "capture";
const seed = 17845293;
const kind = "lagune";
const target = { x: 12, z: 42 };

function shoreClick(width: number, height: number) {
  const view = initialView("lagune");
  const point = new Vector3(target.x, lagoonHeight(target.x, target.z, seed), target.z).sub(view.eye);
  const depth = point.dot(view.forward) * view.tangent;
  return {
    x: Math.round(width / 2 + (height / 2) * point.dot(view.right) / depth),
    y: Math.round(height / 2 - (height / 2) * point.dot(view.up) / depth),
  };
}

test("Messfall lagune", async ({ page, browser }, testInfo) => {
  test.skip(!process.env.HESTIA_V2_LAGOON, "Use run.mjs --suite=lagune with the common measurement lock.");
  const stepCount = Number(process.env.HESTIA_V2_STEP_COUNT);
  expect(stepCount).toBeGreaterThanOrEqual(60);
  await page.bringToFront();
  await page.addInitScript(() => {
    const states = [{ at: Date.now(), state: document.visibilityState }];
    document.addEventListener("visibilitychange", () => states.push({ at: Date.now(), state: document.visibilityState }));
    Object.defineProperty(window, "__hestiaTestVisibility", { value: states });
  });
  const stationaryRefreshMs = await page.evaluate(async () => {
    const stamps: number[] = [];
    while (stamps.length < 61) stamps.push(await new Promise(requestAnimationFrame));
    return stamps.slice(1).map((stamp, index) => stamp - stamps[index]);
  });
  await page.goto(`/?engineV2=lagune&simd=1&gpu=${gpu}&measure=1&seed=${seed}&qualitaet=${quality}`);
  await page.waitForFunction(() =>
    document.querySelector(".sprengplatz[data-state=ready], .sprengplatz[data-state=error]"), undefined, { timeout: 90_000 });
  expect(await page.evaluate(() => window.__engineV2?.fatal)).toBeUndefined();
  const canvas = page.getByLabel("Lagune", { exact: true });
  const canvasSize = await canvas.evaluate(node => ({ width: (node as HTMLCanvasElement).width, height: (node as HTMLCanvasElement).height }));
  expect(canvasSize).toEqual({ width: 1920, height: 1080 });
  const adapter = await page.evaluate(() => window.__engineV2?.adapter);
  await writeFile(testInfo.outputPath("adapter.json"), JSON.stringify([{ kind, adapter }], null, 2));
  expect(adapter?.isFallbackAdapter).toBe(false);
  expect(adapter?.timestampQuery).toBe(true);
  if (gpu === "rx") {
    expectRx7900Xtx(adapter);
  } else {
    expect(adapter?.vendor).toMatch(gpu === "arc" ? /^(intel|0x8086)$/i : /^(nvidia|0x10de)$/i);
    expect(adapter?.device.toLowerCase()).toBe(gpu === "arc" ? "0x7d51" : "0x2db9");
    expect(adapter?.description).toMatch(gpu === "arc" ? /Arc.*Pro 140T/i : /RTX PRO 500/i);
  }

  const position = shoreClick(canvasSize.width, canvasSize.height);
  expect(position.x).toBeGreaterThan(60);
  expect(position.x).toBeLessThan(canvasSize.width - 60);
  expect(position.y).toBeGreaterThan(60);
  expect(position.y).toBeLessThan(canvasSize.height - 60);
  const screenshotStyle = ".sprengplatz-controls { visibility: hidden !important; }";
  const before = await page.screenshot({ path: testInfo.outputPath("lagune-vorher.png"), style: screenshotStyle });
  const memoryBefore = await page.evaluate(() => window.__engineV2!.coreMemoryBytes);
  const firstBudgetFrame = await page.evaluate(() => window.__engineV2!.frames.length + 1);
  const stopCapture = capture ? await recordCompositorFrames(page) : undefined;
  let compositorFrames: CompositorFrame[] | undefined;
  try {
    await page.waitForFunction(({ first, required }) => {
      const probe = window.__engineV2!;
      if (probe.fatal) throw new Error(probe.fatal);
      return probe.frames.length >= first + required &&
        probe.frames.slice(first - 1).filter(frame => frame.gpu && frame.completedAt !== undefined).length >= required;
    }, { first: firstBudgetFrame, required: capture ? 60 : 360 }, { polling: 150, timeout: 80_000 });
    await canvas.click({ position });
    await page.waitForFunction(count => {
      const probe = window.__engineV2!;
      if (probe.fatal) throw new Error(probe.fatal);
      const edit = probe.steps.find(step => step.edits.includes("sphere"));
      const displayed = probe.frames.at(-3);
      return edit && displayed && displayed.step >= edit.report.step + count - 1;
    }, stepCount, { polling: 100, timeout: 35_000 });
  } finally {
    if (stopCapture) compositorFrames = await stopCapture();
  }

  const measurements = await page.evaluate(() => window.__engineV2!);
  const pageVisibility: { at: number; state: string }[] = await page.evaluate(() => Reflect.get(window, "__hestiaTestVisibility"));
  const edit = measurements.steps.find(step => step.edits.includes("sphere"))!;
  const lastBudgetFrame = measurements.frames.filter(frame => frame.completedAt !== undefined).at(-1)?.frame;
  const after = await page.screenshot({ path: testInfo.outputPath("lagune-nachher.png"), style: screenshotStyle });
  const pixels = await changedPixels(page, before, after, position);
  const compositor = compositorFrames && await locateEditInCompositorFrames(page, compositorFrames, edit.endedAt, position);
  const lagoon = { seed, target, position, firstBudgetFrame, lastBudgetFrame, memoryBefore,
    memoryAfter: measurements.coreMemoryBytes, scene: measurements.lagoon };
  await writeFile(testInfo.outputPath("browser.json"), JSON.stringify({
    browser: browser.version(), gpu, simd: "1", fps: "", present: "default", pageVisibility, canvasSize, lagoon, compositor,
    runs: [{ kind, firstStep: edit.report.step, stepCount, measurements, stationaryRefreshMs, changedPixels: pixels }],
  }, null, 2));

  expect(pageVisibility.every(sample => sample.state === "visible")).toBe(true);
  expect(measurements.inputs).toHaveLength(1);
  expect(measurements.inputs[0].kind).toBe("sphere");
  expect(edit.report.removedCells).toBeGreaterThan(0);
  expect(edit.changes.blocks).toBeGreaterThan(0);
  expect(pixels).toBeGreaterThan(100);
  expect(memoryBefore).toBeGreaterThan(0);
  expect(lagoon.memoryAfter).toBeGreaterThanOrEqual(memoryBefore!);
  expect(lagoon.scene?.gpuBytes).toBeGreaterThan(0);
  expect(lagoon.scene?.plantVisibility?.complete).toBe(true);
  expect(lagoon.scene?.plantVisibility?.plantPixels).toBeGreaterThan(0);
  const visibility = lagoon.scene!.plantVisibility!;
  expect(Object.values(visibility.visibleTemplates).filter(count => count > 0).length).toBeGreaterThanOrEqual(25);
  // All four materials must contribute exposed terrain in the actual camera image.
  const ground = lagoon.scene?.groundMaterials ?? [];
  expect(ground.map(entry => entry.role)).toEqual(["sand","rock","vegetated","wetRock"]);
  for (const entry of ground) expect(entry.count, entry.role).toBeGreaterThan(25);
  expect(lagoon.scene?.plantCount).toBeGreaterThanOrEqual(2000);
  expect(Object.values(visibility.visibleTrees).filter(count => count > 0).length).toBeGreaterThanOrEqual(10);
  expect(lagoon.scene?.sightMeters).toBeGreaterThanOrEqual(1000);
  expect(lagoon.scene?.lodMeters).toEqual([0.125, 0.25, 0.5, 1, 2, 4, 8]);
  if (!capture) {
    // Cross the physical boundary using the normal free camera, after the timed window.
    await canvas.focus();
    const flightStart = await page.evaluate(() => window.__engineV2!.frames.length);
    await page.keyboard.down("KeyA");
    try {
      await page.waitForFunction(() => (window.__engineV2?.cameraPosition?.[0] ?? 0) >= 64.2,
        undefined, { timeout: 25_000 });
    } finally {
      await page.keyboard.up("KeyA");
    }
    const flight = await page.evaluate(start => window.__engineV2!.frames.slice(start)
      .filter(frame => frame.gpu && frame.completedAt !== undefined).map(frame => frame.gpu), flightStart);
    await writeFile(testInfo.outputPath("kamerafahrt.json"), JSON.stringify(flight));
    await page.screenshot({ path: testInfo.outputPath("lagune-kernkante.png"), style: screenshotStyle });
    await writeFile(testInfo.outputPath("kameraposition.json"), JSON.stringify(await page.evaluate(() => window.__engineV2?.cameraPosition)));
  }
});
