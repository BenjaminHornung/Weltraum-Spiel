import { expect, test, type Page } from "@playwright/test";
import { writeFile } from "node:fs/promises";
import { Vector3 } from "three";
import { initialView } from "../../src/engine-v2/camera";
import { cellMeters, type TerrainKind } from "../../src/engine-v2/protocol";
import { installGpuTrace, readGpuTrace } from "./gpu-trace";
import { startChromeTrace } from "./chrome-trace";
import { countParityPixels, installLightParity } from "./light-parity";
import { locateEditInCompositorFrames, recordCompositorFrames, type CompositorFrame } from "./compositor-capture";

const smoke = process.env.HESTIA_V2_SERIES !== "1";
const simd = process.env.HESTIA_V2_SIMD === "0" ? "0" : "1";
const shape = process.env.HESTIA_V2_SHAPE === "compound" ? "compound" : "voxels";
const fps = process.env.HESTIA_V2_FPS === "20" ? "20" : "";
const gpu = process.env.HESTIA_V2_GPU === "arc" ? "arc" : "rtx";
const gpuTrace = smoke && process.env.HESTIA_V2_GPU_TRACE === "1";
const lightProfile = process.env.HESTIA_V2_LIGHT_PROFILE as NonNullable<Window["__engineV2Diagnostic"]>["lightProfile"];
const gpuLoad = Number(process.env.HESTIA_V2_GPU_LOAD) || undefined;
const lightParity = process.env.HESTIA_V2_LIGHT_PARITY === "1";
const compositorCapture = process.env.HESTIA_V2_COMPOSITOR_CAPTURE === "1";
const pauseVariant = smoke ? process.env.HESTIA_V2_PAUSE_VARIANT : undefined;
const present = process.env.HESTIA_V2_PRESENT === "every-vsync" || pauseVariant === "every-vsync"
  ? "every-vsync" : process.env.HESTIA_V2_PRESENT === "default" ? "default" : "standard";

function clickPosition(width: number, height: number) {
  const view = initialView();
  // Both reference edits click the upper face at [112,31,80].
  const point = new Vector3(112.5, 32, 80.5).multiplyScalar(cellMeters).sub(view.eye);
  const depth = point.dot(view.forward) * view.tangent;
  return {
    x: Math.round(width / 2 + height / 2 * point.dot(view.right) / depth),
    y: Math.round(height / 2 - height / 2 * point.dot(view.up) / depth),
  };
}

async function ready(page: Page, terrain: TerrainKind) {
  const settings = new URLSearchParams({ engineV2: terrain, simd, shape, gpu, measure: "1" });
  if (fps) settings.set("fps", fps);
  if (present !== "default") settings.set("present", present);
  await page.goto(`/?${settings}`);
  await page.waitForFunction(() => document.querySelector(".sprengplatz[data-state=ready], .sprengplatz[data-state=error]"),
    undefined, { timeout: 35_000 });
  const fatal = await page.evaluate(() => window.__engineV2?.fatal);
  expect(fatal).toBeUndefined();
  await expect(page.getByRole("status")).toBeHidden();
}

async function changedPixels(page: Page, before: Buffer, after: Buffer, position: { x: number; y: number }) {
  return page.evaluate(async ({ images, position }) => {
    const size = 120;
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = size;
    const context = canvas.getContext("2d", { willReadFrequently: true })!;
    const pixels = await Promise.all(images.map(async src => {
      const img = new Image();
      img.src = `data:image/png;base64,${src}`;
      await img.decode();
      // Each read is synchronous with its draw, so both images can use the same scratch canvas.
      context.drawImage(img, Math.round(position.x) - size / 2, Math.round(position.y) - size / 2,
        size, size, 0, 0, size, size);
      return context.getImageData(0, 0, size, size).data;
    }));
    let changed = 0;
    for (let index = 0; index < pixels[0].length; index += 4) {
      const difference = Math.abs(pixels[0][index] - pixels[1][index]) +
        Math.abs(pixels[0][index + 1] - pixels[1][index + 1]) + Math.abs(pixels[0][index + 2] - pixels[1][index + 2]);
      if (difference > 24) changed++;
    }
    return changed;
  }, { images: [before.toString("base64"), after.toString("base64")], position });
}

for (const kind of ["sphere", "grenade", "haufen"] as const) {
test(`Messfall ${kind}`, async ({ page, browser }, testInfo) => {
  if (pauseVariant === "direct-off") {
    await page.goto("chrome://version/");
    const flagPresent = await page.locator("#command_line").evaluate(node =>
      node.textContent?.split(/\s+/).includes("--disable-direct-composition") ?? false);
    expect(flagPresent).toBe(true);
    await page.goto("about:blank");
  }
  if (lightParity) await installLightParity(page, process.env.HESTIA_V2_PARITY_FAULT === "1");
  if (gpuTrace || pauseVariant) {
    await installGpuTrace(page, process.env.HESTIA_V2_NO_TIMESTAMPS === "1", pauseVariant === "pool");
  }
  if (lightProfile || gpuLoad || pauseVariant === "timer" || pauseVariant === "static") {
    await page.addInitScript(settings => { window.__engineV2Diagnostic = settings; }, {
      lightProfile, gpuLoad, timerThrottle: pauseVariant === "timer", omitDynamicProjection: pauseVariant === "static",
    });
  }
  await page.bringToFront();
  await page.addInitScript(() => {
    const visibility = [{ state: document.visibilityState, at: performance.timeOrigin + performance.now() }];
    document.addEventListener("visibilitychange", () => {
      visibility.push({ state: document.visibilityState, at: performance.timeOrigin + performance.now() });
    });
    Object.defineProperty(window, "__hestiaTestVisibility", { value: visibility });
  });
  const refresh = await page.evaluate(async count => {
    if (document.hidden) throw new Error("Chrome page is not visible.");
    const stamps: number[] = [];
    while (stamps.length < count + 1) stamps.push(await new Promise(requestAnimationFrame));
    return stamps.slice(1).map((stamp, index) => stamp - stamps[index]);
  }, smoke ? 6 : 60);
  const pile = kind === "haufen";
  const stopTrace = process.env.HESTIA_V2_CHROME_TRACE === "1" ? await startChromeTrace(browser) : undefined;
  if (stopTrace) await page.addInitScript(() => performance.mark(`hestia-epoch-${performance.timeOrigin + performance.now()}`));
  await ready(page, pile ? "haufen" : "sprengplatz");
  const adapter = await page.evaluate(() => window.__engineV2?.adapter);
  await writeFile(testInfo.outputPath("adapter.json"), JSON.stringify([{ kind, adapter }], null, 2));
  const expectedAdapter = gpu === "arc" ? { device: "0x7d51", vendor: /^(intel|0x8086)$/i, name: /Arc.*Pro 140T/i }
    : { device: "0x2db9", vendor: /^(nvidia|0x10de)$/i, name: /RTX PRO 500/i };
  expect(adapter?.isFallbackAdapter).toBe(false);
  if (!smoke) {
    expect(adapter?.vendor).toMatch(expectedAdapter.vendor);
    expect(adapter?.device.toLowerCase()).toBe(expectedAdapter.device);
    expect(adapter?.description).toMatch(expectedAdapter.name);
    expect(adapter?.timestampQuery).toBe(true);
  }

  const { width, height } = page.viewportSize()!;
  const canvasSize = await page.getByLabel(pile ? "Haufen" : "Sprengplatz", { exact: true })
    .evaluate(canvas => ({ width: (canvas as HTMLCanvasElement).width, height: (canvas as HTMLCanvasElement).height }));
  expect(canvasSize).toEqual({ width, height });
  const position = clickPosition(width, height);
  const stopCapture = compositorCapture && !pile ? await recordCompositorFrames(page) : undefined;
  let compositorFrames: CompositorFrame[] | undefined;
  let before: Buffer | undefined;
  if (!pile) {
    if (kind === "sphere") {
      await page.keyboard.press("x");
      await page.keyboard.press("x");
      await expect(page.getByRole("button", { name: "Kugelexplosion" })).toBeVisible();
    }
    before = await page.screenshot({ path: testInfo.outputPath(`${kind}-before.png`) });
    const capturedAt = await page.evaluate(() => window.__engineV2!.frames.length);
    await page.waitForFunction(count => (window.__engineV2?.frames.length ?? 0) >= count, capturedAt + (smoke ? 3 : 30));
  }

  // M's smoke observes the first quiet debris long enough to include the return delay.
  const stepCount = Number(process.env.HESTIA_V2_STEP_COUNT) || (smoke ? (kind === "grenade" ? 240 : 90) : pile ? 1800 : 300);
  try {
    if (!pile) await page.getByLabel("Sprengplatz", { exact: true }).click({ position });
    await page.waitForFunction(({ kind, stepCount }) => {
      const probe = window.__engineV2!;
      if (probe.fatal) throw new Error(probe.fatal);
      const start = kind === "haufen" ? 1 : probe.steps.find(sample => sample.edits.includes(kind))?.report.step;
      return start !== undefined && probe.timeScale.length > 0 &&
        probe.frames.some(frame => frame.step >= start + stepCount - 1 && frame.completedAt !== undefined);
    }, { kind, stepCount }, { timeout: smoke ? 20_000 : 100_000 });
  } finally {
    if (stopTrace) await stopTrace(testInfo.outputPath("chrome-trace.json.gz"));
    if (stopCapture) compositorFrames = await stopCapture();
  }
  const measurements = await page.evaluate(() => window.__engineV2!);
  const pageVisibility = await page.evaluate(() => Reflect.get(window, "__hestiaTestVisibility"));
  if (fps && present !== "standard") expect(measurements.repeatedPresents?.length).toBeGreaterThan(0);
  if (gpuTrace || pauseVariant) await writeFile(testInfo.outputPath("gpu-trace.json"), JSON.stringify(await readGpuTrace(page), null, 2));
  const firstStep = pile ? 1 : measurements.steps.find(sample => sample.edits.includes(kind))!.report.step;
  const steps = measurements.steps.filter(({ report }) => report.step >= firstStep && report.step < firstStep + stepCount);
  const after = await page.screenshot({ path: testInfo.outputPath(pile ? "haufen.png" : `${kind}-after.png`) });
  const pixels = before ? await changedPixels(page, before, after, position) : null;
  const parity = lightParity ? await countParityPixels(page, after) : undefined;
  const compositor = compositorFrames && await locateEditInCompositorFrames(page, compositorFrames,
    steps[0].endedAt, position);
  // Save evidence before assertions so an acceptance miss retains its trace.
  await writeFile(testInfo.outputPath("browser.json"), JSON.stringify({ browser: browser.version(), simd, shape, fps, gpu, present, pauseVariant,
    lightProfile, gpuLoad, canvasSize, pageVisibility, parity, compositor,
    runs: [{ kind, firstStep, stepCount, stationaryRefreshMs: refresh, measurements, changedPixels: pixels }] }, null, 2));

  if (compositor) expect(compositor.framesToChange, "edit visible in a compositor capture").not.toBeNull();
  if (parity) {
    expect(parity.mismatches, "pixels where the BVH and the linear scan disagree").toBe(0);
    expect(parity.bodyHits, "pixels with a body occluder in the linear scan").toBeGreaterThan(0);
  }
  expect(steps).toHaveLength(stepCount);
  expect(steps.some(({ report }) => report.movingBodies > 0)).toBe(true);
  expect(steps.every(({ report, changes }) => report.returnedBodies === changes.removedBodies &&
    (!changes.removedBodies || changes.blocks > 0))).toBe(true);
  if (pile) {
    const spawned = Math.max(...steps.map(({ report }) => report.spawnedHaufenBodies));
    expect(spawned).toBeGreaterThan(0);
    if (stepCount >= 600) expect(spawned).toBe(200);
    expect(Math.max(...steps.map(({ report }) => report.escapedOverWall))).toBe(0);
    expect(Math.max(...steps.map(({ report }) => report.escapedThroughWall))).toBe(0);
    expect(Math.max(...steps.map(({ report }) => report.escapedThroughFloor))).toBe(0);
  } else {
    expect(measurements.inputs).toHaveLength(1);
    expect(measurements.inputs[0]).toMatchObject({ kind, cell: [112, 31, 80] });
    const removed = steps.reduce((count, { report }) => count + report.removedCells, 0);
    if (kind === "grenade") expect(removed).toBe(5000);
    else expect(removed).toBeGreaterThan(0);
    expect(pixels).toBeGreaterThan(100);
  }
  const changed = steps.find(({ changes, report }) => pile ? changes.createdBodies > 0 : report.removedCells > 0)!;
  const frame = measurements.frames.find(item => item.changedSteps.includes(changed.report.step))!;
  const visibility = frame.shown.find(sample => sample.step === changed.report.step)!;
  expect(visibility.framesToSubmit).toBeLessThanOrEqual(2);
  expect(visibility.toDoneMs).toBeGreaterThanOrEqual(0);
  if (gpuLoad) {
    expect(fps).toBe("");
    expect(measurements.repeatedPresents).toBeUndefined();
    expect(measurements.frames.every(frame => frame.skipped.throttle === 0)).toBe(true);
    expect(measurements.frames.some(frame => (frame.gpu?.loadMs ?? 0) > 0)).toBe(true);
  }
  if (adapter?.timestampQuery) {
    expect(measurements.frames.some(({ step, gpu: timings }) => step >= firstStep && timings &&
      timings.rasterMs > 0 && timings.halfLightMs > 0 && timings.composeMs > 0)).toBe(true);
  }
});
}

test("Bisherige Startpfade und Messschalter", async ({ page }, testInfo) => {
  test.skip(!smoke, "Bestehende Routen gehören zum Funktions-Smoke.");
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-graphics-settings-ready", "true");
  await expect(page.locator("#debug-scene")).toBeVisible();
  await page.screenshot({ path: testInfo.outputPath("normal.png") });
  await page.goto("/?hestiaPrototype=1");
  await expect(page.locator("body")).toHaveAttribute("data-hestia-prototype-state", "Ready", { timeout: 30_000 });
  await page.screenshot({ path: testInfo.outputPath("hestia-prototype.png") });
  await page.goto("/?surfaceLab=1");
  await expect(page.locator("body")).toHaveAttribute("data-surface-lab-state", "Ready");
  await page.screenshot({ path: testInfo.outputPath("surface-lab.png") });
  await page.goto("/?engineV2=sprengplatz");
  await expect(page.locator(".sprengplatz")).toHaveAttribute("data-state", "ready", { timeout: 35_000 });
  expect(await page.evaluate(() => "__engineV2" in window)).toBe(false);
});
