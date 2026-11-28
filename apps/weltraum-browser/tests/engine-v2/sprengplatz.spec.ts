import { expect, test, type Page } from "@playwright/test";
import { writeFile } from "node:fs/promises";
import { Vector3 } from "three";
import { initialView } from "../../src/engine-v2/camera";
import { cellMeters } from "../../src/engine-v2/protocol";
import type { EngineV2Measurement } from "../../src/engine-v2";

const smoke = process.env.HESTIA_V2_SERIES !== "1";
const simd = process.env.HESTIA_V2_SIMD === "0" ? "0" : "1";
const shape = process.env.HESTIA_V2_SHAPE === "voxels" ? "voxels" : "compound";
const fps = process.env.HESTIA_V2_FPS === "20" ? "20" : "";
const settings = new URLSearchParams({ engineV2: "sprengplatz", simd, shape, measure: "1" });
if (fps) settings.set("fps", fps);

// Reference cells from docs/hestia/engine-v2/phase-2/2.1/kern/STATUS.md.
// Aim at the center of the exposed face, so an updated reference needs only its cell and face here.
const scenarios = [
  { kind: "cut", cell: [34, 12, 34], face: [0, 0.5, 0.5], removed: 64 },
  { kind: "grenade", cell: [112, 31, 80], face: [0.5, 1, 0.5], removed: 5000 },
] as const;

function clickPosition({ cell, face }: typeof scenarios[number], width: number, height: number) {
  const view = initialView();
  const point = new Vector3(...cell).add(new Vector3(...face)).multiplyScalar(cellMeters).sub(view.eye);
  const depth = point.dot(view.forward) * view.tangent;
  return {
    x: Math.round(width / 2 + height / 2 * point.dot(view.right) / depth),
    y: Math.round(height / 2 - height / 2 * point.dot(view.up) / depth),
  };
}

async function ready(page: Page) {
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

test("Sprengplatz · Terrain und fallende Körper", async ({ page, browser }, testInfo) => {
  const refresh = await page.evaluate(async count => {
    if (document.hidden) throw new Error("Chrome page is not visible.");
    const stamps: number[] = [];
    while (stamps.length < count + 1) stamps.push(await new Promise(requestAnimationFrame));
    return stamps.slice(1).map((stamp, index) => stamp - stamps[index]);
  }, smoke ? 6 : 60);
  const runs: { kind: string; stationaryRefreshMs: number[]; measurements: EngineV2Measurement; changedPixels: number }[] = [];
  const adapters: { kind: string; adapter?: EngineV2Measurement["adapter"] }[] = [];
  for (const scenario of scenarios) {
    await ready(page);
    if (!smoke) {
      const adapter = await page.evaluate(() => window.__engineV2?.adapter);
      adapters.push({ kind: scenario.kind, adapter });
      await writeFile(testInfo.outputPath("adapter.json"), JSON.stringify(adapters, null, 2));
      expect(adapter?.vendor.toLowerCase()).toMatch(/^(nvidia|0x10de)$/);
      expect(adapter?.device.toLowerCase()).toBe("0x2db9");
      expect(adapter?.description).toMatch(/\bRTX PRO 500\b/i);
      expect(adapter?.isFallbackAdapter).toBe(false);
      expect(adapter?.timestampQuery).toBe(true);
    }
    const { width, height } = page.viewportSize()!;
    const position = clickPosition(scenario, width, height);
    const canvas = page.getByLabel("Sprengplatz", { exact: true });
    if (scenario.kind === "cut") {
      await page.keyboard.press("x");
      await expect(page.getByRole("button", { name: "Einzelschnitt (S)" })).toBeVisible();
    }
    const before = await page.screenshot({ path: testInfo.outputPath(`${scenario.kind}-before.png`) });
    const capturedAt = await page.evaluate(() => window.__engineV2!.frames.length);
    await page.waitForFunction(count => (window.__engineV2?.frames.length ?? 0) >= count, capturedAt + (smoke ? 3 : 30));
    await canvas.click({ position });
    const warmTail = smoke ? 12 : 180;
    await page.waitForFunction(({ kind, warmTail }) => {
      const probe = window.__engineV2!;
      const edit = probe.steps.find(sample => sample.edits.includes(kind));
      if (probe.fatal) throw new Error(probe.fatal);
      return edit && probe.steps.at(-1)!.report.step >= edit.report.step + warmTail &&
        probe.frames.some(frame => frame.step >= edit.report.step + warmTail && frame.completedAt !== undefined);
    }, { kind: scenario.kind, warmTail });
    const measurement = await page.evaluate(() => window.__engineV2!);
    const edit = measurement.steps.find(sample => sample.edits.includes(scenario.kind))!;
    const frame = measurement.frames.find(item => item.editSteps.includes(edit.report.step))!;
    expect(measurement.inputs).toHaveLength(1);
    expect(measurement.inputs[0]).toMatchObject({ kind: scenario.kind, cell: scenario.cell });
    expect(edit.report.removedCells).toBe(scenario.removed);
    expect(edit.report.newBodies).toBeGreaterThan(0);
    const movingSteps = new Set(measurement.steps.filter(({ report }) =>
      report.step >= edit.report.step && report.movingBodies > 0).map(({ report }) => report.step));
    expect(movingSteps.size).toBeGreaterThan(0);
    expect(frame.shown.find(sample => sample.step === edit.report.step)?.toDoneMs).toBeGreaterThanOrEqual(0);
    expect(frame.cpuIntervalMs).toBeGreaterThan(0);
    if (fps) {
      const frames = measurement.frames.slice(capturedAt);
      expect(frames.length).toBeGreaterThan(2);
      expect((frames.at(-1)!.animationAt - frames[0].animationAt) / (frames.length - 1)).toBeGreaterThanOrEqual(45);
    }
    expect(measurement.adapter?.isFallbackAdapter).toBe(false);
    if (measurement.adapter?.timestampQuery) {
      // A short single-body fall can end between two throttled GPU-timed frames, so any frame from the edit on counts.
      expect(measurement.frames.some(({ step, gpu }) => step >= edit.report.step && gpu &&
        gpu.rasterMs > 0 && gpu.halfLightMs > 0 && gpu.composeMs > 0)).toBe(true);
    }
    const after = await page.screenshot({ path: testInfo.outputPath(`${scenario.kind}-after.png`) });
    const pixels = await changedPixels(page, before, after, position);
    expect(pixels).toBeGreaterThan(scenario.kind === "cut" ? 5 : 100);
    runs.push({ kind: scenario.kind, stationaryRefreshMs: refresh, measurements: measurement, changedPixels: pixels });
  }
  await writeFile(testInfo.outputPath("browser.json"), JSON.stringify({ browser: browser.version(), simd, shape, fps, runs }, null, 2));
});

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
