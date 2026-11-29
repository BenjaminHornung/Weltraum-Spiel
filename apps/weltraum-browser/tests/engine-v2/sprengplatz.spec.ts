import { expect, test, type Page } from "@playwright/test";
import { writeFile } from "node:fs/promises";
import { Vector3 } from "three";
import { initialView } from "../../src/engine-v2/camera";
import { cellMeters, type Cell, type HaufenCount, type ScheduledSphere, type TerrainKind,
  type WorkerCommand } from "../../src/engine-v2/protocol";
import { installGpuTrace, readGpuTrace } from "./gpu-trace";
import { startChromeTrace } from "./chrome-trace";
import { countParityPixels, installLightParity } from "./light-parity";
import { locateEditInCompositorFrames, recordCompositorFrames, type CompositorFrame } from "./compositor-capture";

const smoke = process.env.HESTIA_V2_SERIES !== "1";
const simd = process.env.HESTIA_V2_SIMD === "0" ? "0" : "1";
const workBudget = smoke ? undefined : process.env.HESTIA_V2_WORK_BUDGET || undefined;
const fps = process.env.HESTIA_V2_FPS === "20" ? "20" : "";
const gpu = process.env.HESTIA_V2_GPU === "arc" ? "arc" : "rtx";
const gpuTrace = smoke && process.env.HESTIA_V2_GPU_TRACE === "1";
const lightProfile = process.env.HESTIA_V2_LIGHT_PROFILE as NonNullable<Window["__engineV2Diagnostic"]>["lightProfile"];
const gpuLoad = Number(process.env.HESTIA_V2_GPU_LOAD) || undefined;
const queueLimit = process.env.HESTIA_V2_QUEUE_LIMIT === "1" ? 1 : process.env.HESTIA_V2_QUEUE_LIMIT === "2" ? 2 : undefined;
const lightParity = process.env.HESTIA_V2_LIGHT_PARITY === "1";
const compositorCapture = process.env.HESTIA_V2_COMPOSITOR_CAPTURE === "1";
const fixedSteps = Number(process.env.HESTIA_V2_STEP_COUNT) || undefined;
const pauseVariant = smoke ? process.env.HESTIA_V2_PAUSE_VARIANT : undefined;
const present = process.env.HESTIA_V2_PRESENT === "every-vsync" || pauseVariant === "every-vsync"
  ? "every-vsync" : process.env.HESTIA_V2_PRESENT === "standard" ? "standard" : "default";

// Package 2.3b kernel contract. The worker applies these before the named step.
const referenceHit: Cell = [112, 51, 80];
const repeatedSphereCells: Cell[] = [
  referenceHit,
  [184, 31, 136], [256, 31, 136], [328, 31, 136],
  [184, 31, 208], [256, 31, 208], [328, 31, 208],
  [184, 31, 280], [256, 31, 280], [328, 31, 280],
];
const sphereSchedule: ScheduledSphere[] = repeatedSphereCells.map((cell, index) => ({ cell, step: 61 + index * 120 }));
const repeatedSpheresEndStep = sphereSchedule.at(-1)!.step + 2400;
// The shaft contacts the ground around step 143. Leave time for Chrome to capture the almost horizontal tower.
const towerCaptureOffset = 130;

function clickPosition(width: number, height: number) {
  const view = initialView();
  const [x, y, z] = referenceHit;
  const point = new Vector3(x + 0.5, y + 1, z + 0.5).multiplyScalar(cellMeters).sub(view.eye);
  const depth = point.dot(view.forward) * view.tangent;
  return {
    x: Math.round(width / 2 + height / 2 * point.dot(view.right) / depth),
    y: Math.round(height / 2 - height / 2 * point.dot(view.up) / depth),
  };
}

async function ready(page: Page, terrain: TerrainKind, count?: HaufenCount) {
  const structure = terrain === "halle" || terrain === "turm";
  const settings = new URLSearchParams({ engineV2: structure ? "einsturz" : terrain, simd, gpu, measure: "1" });
  if (structure) settings.set("bauwerk", terrain);
  if (count !== undefined && count !== 200) settings.set("count", String(count));
  if (workBudget) settings.set("workBudget", workBudget);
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

const scenarios = [
  { kind: "sphere" }, { kind: "grenade" }, { kind: "repeat-sphere" },
  ...([200, 400, 800] as const).map(count => ({ kind: "haufen" as const, count })),
  { kind: "halle" }, { kind: "turm" },
] as const;
for (const scenario of scenarios) {
const { kind } = scenario;
const count = "count" in scenario ? scenario.count : undefined;
const collapse = kind === "halle" || kind === "turm";
const editKind = collapse ? "structure-blast" : kind;
test(`Messfall ${kind}${count ? ` ${count}` : ""}`, async ({ page, browser }, testInfo) => {
  const repeatedSpheres = kind === "repeat-sphere";
  if (repeatedSpheres) {
    if (smoke) test.setTimeout(160_000);
    await page.addInitScript(schedule => {
      const postMessage = Worker.prototype.postMessage;
      Worker.prototype.postMessage = function (this: Worker,
        ...args: [message: unknown, transferOrOptions?: Transferable[] | StructuredSerializeOptions]) {
        const command = args[0] as WorkerCommand | undefined;
        if (command?.type === "start" && command.terrain === "sprengplatz" && command.measure && command.wasmUrl) {
          args[0] = { ...command, sphereSchedule: schedule };
        }
        Reflect.apply(postMessage, this, args);
      };
    }, sphereSchedule);
  }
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
  if (lightProfile || gpuLoad || queueLimit || pauseVariant === "timer" || pauseVariant === "static") {
    await page.addInitScript(settings => { window.__engineV2Diagnostic = settings; }, {
      lightProfile, gpuLoad, queueLimit, timerThrottle: pauseVariant === "timer", omitDynamicProjection: pauseVariant === "static",
    } satisfies NonNullable<Window["__engineV2Diagnostic"]>);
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
  await ready(page, pile || collapse ? kind : "sprengplatz", count);
  const adapter = await page.evaluate(() => window.__engineV2?.adapter);
  await writeFile(testInfo.outputPath("adapter.json"), JSON.stringify([{ kind, adapter }], null, 2));
  const expectedAdapter = gpu === "arc" ? { device: "0x7d51", vendor: /^(intel|0x8086)$/i, name: /Arc.*Pro 140T/i }
    : { device: "0x2db9", vendor: /^(nvidia|0x10de)$/i, name: /RTX PRO 500/i };
  expect(adapter?.isFallbackAdapter).toBe(false);
  if (!smoke || process.env.HESTIA_V2_GPU) {
    expect(adapter?.vendor).toMatch(expectedAdapter.vendor);
    expect(adapter?.device.toLowerCase()).toBe(expectedAdapter.device);
    expect(adapter?.description).toMatch(expectedAdapter.name);
  }
  if (!smoke) expect(adapter?.timestampQuery).toBe(true);

  const { width, height } = page.viewportSize()!;
  const canvasName = pile ? "Haufen" : kind === "halle" ? "Halle" : kind === "turm" ? "Turm" : "Sprengplatz";
  const canvasSize = await page.getByLabel(canvasName, { exact: true })
    .evaluate(canvas => ({ width: (canvas as HTMLCanvasElement).width, height: (canvas as HTMLCanvasElement).height }));
  expect(canvasSize).toEqual({ width, height });
  const position = collapse ? { x: width / 2, y: height / 2 } : clickPosition(width, height);
  const stopCapture = compositorCapture && !pile && !collapse && !repeatedSpheres
    ? await recordCompositorFrames(page) : undefined;
  let compositorFrames: CompositorFrame[] | undefined;
  let before: Buffer | undefined;
  if (!pile && !repeatedSpheres) {
    if (kind === "sphere") {
      await page.keyboard.press("x");
      await page.keyboard.press("x");
      await expect(page.getByRole("button", { name: "Kugelexplosion" })).toBeVisible();
    }
    before = await page.screenshot({ path: testInfo.outputPath(`${kind}-before.png`) });
    const capturedAt = await page.evaluate(() => window.__engineV2!.frames.length);
    await page.waitForFunction(count => (window.__engineV2?.frames.length ?? 0) >= count, capturedAt + (smoke ? 3 : 30));
  }

  const minimumSteps = smoke ? (kind === "grenade" || collapse ? 240 : 90)
    : pile ? 1800 : collapse ? 1200 : 300;
  const maxObservationMs = smoke ? (repeatedSpheres ? 120_000 : pile ? 45_000 : 25_000) : 210_000;
  let observation;
  let duringCapture: { shownStep: number; requestedAt: number; finishedAt: number } | undefined;
  try {
    if (collapse) {
      await page.getByRole("button", { name: "Explosion auslösen" }).click();
      const captureFrame = await page.waitForFunction(towerOffset => {
        const probe = window.__engineV2!;
        if (probe.fatal) throw new Error(probe.fatal);
        const anchor = towerOffset === 0
          ? probe.steps.find(({ report }) => report.impactBodyFragments > 0)
          : probe.steps.find(({ edits }) => edits.includes("structure-blast"));
        const frame = probe.frames.slice(-3).reverse().find(({ completedAt }) => completedAt !== undefined);
        return anchor && frame && frame.step >= anchor.report.step + towerOffset ? frame.step : false;
      }, kind === "turm" ? towerCaptureOffset : 0, { polling: 20, timeout: smoke ? 18_000 : 60_000 });
      const shownStep = await captureFrame.jsonValue() as number;
      const requestedAt = await page.evaluate(() => performance.timeOrigin + performance.now());
      await page.screenshot({ path: testInfo.outputPath(`${kind}-during.png`) });
      const finishedAt = await page.evaluate(() => performance.timeOrigin + performance.now());
      duringCapture = { shownStep, requestedAt, finishedAt };
    } else if (!pile && !repeatedSpheres) {
      await page.getByLabel("Sprengplatz", { exact: true }).click({ position });
    }
    const end = await page.waitForFunction(({ kind, collapse, editKind, count, minimumSteps, maxObservationMs, smoke, endStep, fixedSteps }) => {
      const probe = window.__engineV2!;
      if (probe.fatal) throw new Error(probe.fatal);
      const start = kind === "haufen" || endStep !== undefined ? probe.steps[0] :
        probe.steps.find(sample => sample.edits.some(edit => edit === editKind));
      const last = probe.steps.at(-1);
      if (!start || !last || probe.timeScale.length === 0) return false;
      const stepCount = last.report.step - start.report.step + 1;
      const elapsedMs = last.endedAt - start.startedAt;
      const targetStep = endStep ?? (fixedSteps === undefined ? undefined : start.report.step + fixedSteps - 1);
      if (targetStep !== undefined) {
        const complete = last.report.step >= targetStep;
        if (!complete && elapsedMs < maxObservationMs) return false;
        return { firstStep: start.report.step, stepCount: complete ? targetStep - start.report.step + 1 : stepCount,
          settled: null, observationLimitReached: !complete };
      }
      const observed = stepCount >= minimumSteps;
      const spawned = count === undefined || last.report.spawnedHaufenBodies === count;
      const quiet = stepCount >= 120 && probe.steps.slice(-120).every(({ report }) => report.movingBodies === 0 &&
        report.generationPending === 0 && report.connectivityPending === 0 &&
        report.releaseQueueLength === 0 && report.impactPending === 0);
      const longScene = kind === "haufen" || collapse;
      const fullSeconds = probe.timeScale.slice(-3);
      const realTime = fullSeconds.length === 3 && fullSeconds.every(sample => sample.steps >= 59);
      if (elapsedMs >= maxObservationMs || (observed && spawned && (!longScene || smoke || (quiet && realTime)))) {
        return { firstStep: start.report.step, stepCount, settled: longScene ? spawned && quiet : null,
          observationLimitReached: elapsedMs >= maxObservationMs };
      }
      return false;
    }, { kind, collapse, editKind, count, minimumSteps, maxObservationMs, smoke, fixedSteps,
      endStep: repeatedSpheres ? repeatedSpheresEndStep : undefined }, { polling: 250, timeout: maxObservationMs + 15_000 });
    observation = await end.jsonValue() as
      { firstStep: number; stepCount: number; settled: boolean | null; observationLimitReached: boolean };
    await page.waitForFunction(step => window.__engineV2!.frames.slice(-12)
      .some(frame => frame.step >= step && frame.completedAt !== undefined),
    observation.firstStep + observation.stepCount - 1, { polling: 100, timeout: 8000 });
  } finally {
    if (stopTrace) await stopTrace(testInfo.outputPath("chrome-trace.json.gz"));
    if (stopCapture) compositorFrames = await stopCapture();
  }
  const measurements = await page.evaluate(() => window.__engineV2!);
  const pageVisibility = await page.evaluate(() => Reflect.get(window, "__hestiaTestVisibility"));
  if (fps && present !== "standard") expect(measurements.repeatedPresents?.length).toBeGreaterThan(0);
  if (gpuTrace || pauseVariant) await writeFile(testInfo.outputPath("gpu-trace.json"), JSON.stringify(await readGpuTrace(page), null, 2));
  const { firstStep, stepCount } = observation;
  const steps = measurements.steps.filter(({ report }) => report.step >= firstStep && report.step < firstStep + stepCount);
  const impact = collapse ? steps.find(({ report }) => report.impactBodyFragments > 0) : undefined;
  const shaftContact = kind === "turm" ? steps.find(({ report }) =>
    report.step >= firstStep + towerCaptureOffset && report.impactPending > 0) : undefined;
  const duringCollapse = duringCapture && { ...duringCapture, impactStep: impact?.report.step,
    shaftContactStep: shaftContact?.report.step };
  const after = await page.screenshot({ path: testInfo.outputPath(pile ? "haufen.png" : `${kind}-after.png`) });
  const pixels = before ? await changedPixels(page, before, after, position) : null;
  const parity = lightParity ? await countParityPixels(page, after) : undefined;
  const compositor = compositorFrames && await locateEditInCompositorFrames(page, compositorFrames,
    steps[0].endedAt, position);
  // Save evidence before assertions so an acceptance miss retains its trace.
  await writeFile(testInfo.outputPath("browser.json"), JSON.stringify({ browser: browser.version(), simd, fps, gpu, present, pauseVariant,
    lightProfile, gpuLoad, queueLimit, canvasSize, pageVisibility, parity, compositor,
    runs: [{ kind, count, workBudgetMs: workBudget ? Number(workBudget) : undefined, ...observation, duringCollapse,
      sphereSchedule: repeatedSpheres ? sphereSchedule : undefined,
      stationaryRefreshMs: refresh, measurements, changedPixels: pixels }] }, null, 2));

  if (compositor) expect(compositor.framesToChange, "edit visible in a compositor capture").not.toBeNull();
  if (parity) {
    expect(parity.mismatches, "pixels where the BVH and the linear scan disagree").toBe(0);
    expect(parity.bodyHits, "pixels with a body occluder in the linear scan").toBeGreaterThan(0);
  }
  expect(steps).toHaveLength(stepCount);
  expect(measurements.queueLimit).toBe(queueLimit ?? 2);
  if (fixedSteps !== undefined) expect(stepCount).toBe(fixedSteps);
  expect(steps.some(({ report }) => report.movingBodies > 0)).toBe(true);
  expect(steps.every(({ report, changes }) => changes.removedBodies >= report.returnedBodies + report.escapedDebrisBodies &&
    (!report.returnTransfers.some(transfer => transfer.terrainCells > 0) || changes.blocks > 0))).toBe(true);
  expect(steps.every(({ report }) => report.initialCells === report.terrainCells + report.bodyCells + report.particleCells +
    report.directRemovedCellsTotal + report.unspawnedCells)).toBe(true);
  expect(steps.every(({ report }) => Math.abs(report.initialMassKg - report.terrainMassKg - report.bodyMassKg -
    report.particleMassKg - report.directRemovedMassKg - report.unspawnedMassKg) <= report.initialMassKg * 1e-6)).toBe(true);
  if (pile) {
    const spawned = Math.max(...steps.map(({ report }) => report.spawnedHaufenBodies));
    expect(spawned).toBeGreaterThan(0);
    if (fixedSteps === undefined || fixedSteps >= 600) expect(spawned).toBe(count);
    if (smoke || fixedSteps !== undefined) {
      expect(Math.max(...steps.map(({ report }) => report.escapedOverWall))).toBe(0);
      expect(Math.max(...steps.map(({ report }) => report.escapedThroughWall))).toBe(0);
      expect(Math.max(...steps.map(({ report }) => report.escapedThroughFloor))).toBe(0);
    }
  } else if (repeatedSpheres) {
    expect(firstStep).toBe(1);
    expect(steps.filter(sample => sample.edits.includes("sphere")).map(({ report }) => report.step))
      .toEqual(sphereSchedule.map(({ step }) => step));
    expect(steps.filter(sample => sample.edits.includes("sphere")).every(({ report }) => report.removedCells > 0))
      .toBe(true);
    expect(steps.at(-1)!.report.step).toBe(repeatedSpheresEndStep);
    expect(steps.every(({ report }) => [report.bodyCount, report.releaseWaitMaxSteps, report.releaseWaitMeanSteps,
      report.oldestQueuedWaitSteps, report.overloadParticleFragments, report.escapedDebrisBodies,
      report.escapedDebrisCells].every(Number.isFinite))).toBe(true);
    const last = steps.at(-1)!.report;
    expect(steps.every(({ report }) => report.returnTransfers.length === report.returnedBodies)).toBe(true);
    const returns = steps.flatMap(({ report }) => report.returnTransfers);
    expect(returns).toHaveLength(last.returnStats.bodies);
    expect(returns.filter(transfer => transfer.terrainCells > 0)).toHaveLength(last.returnStats.terrainBodies);
    expect(returns.every(transfer => transfer.beforeCells === transfer.terrainCells + transfer.particleCells &&
      Math.abs(transfer.beforeMassKg - transfer.terrainMassKg - transfer.particleMassKg) <= transfer.beforeMassKg * 1e-6))
      .toBe(true);
    if (smoke) {
      expect(last.releaseQueueLength).toBe(0);
      expect(last.bodyCount).toBeLessThan(Math.max(...steps.map(({ report }) => report.bodyCount)));
    }
  } else if (collapse) {
    expect(measurements.inputs).toHaveLength(1);
    expect(measurements.inputs[0].kind).toBe("structure-blast");
    expect(steps.reduce((sum, { report }) => sum + report.removedCells, 0)).toBe(kind === "halle" ? 1152 : 4608);
    expect(impact).toBeDefined();
    expect(steps.some(({ report }) => report.impactTerrainCells > 0)).toBe(true);
    expect(duringCollapse).toBeDefined();
    if (kind === "turm") {
      expect(shaftContact, "shaft contact after the initial foot contacts").toBeDefined();
      expect(shaftContact!.report.step - firstStep).toBeGreaterThanOrEqual(140);
      expect(shaftContact!.report.step - firstStep).toBeLessThanOrEqual(145);
      expect(impact!.report.step).toBeGreaterThan(shaftContact!.report.step);
      expect(steps.find(({ report }) => report.step === duringCapture!.shownStep)?.report.bodyCount).toBe(1);
      expect(duringCapture!.finishedAt, "tower screenshot completed before shaft contact").toBeLessThan(shaftContact!.startedAt);
    }
    expect(pixels).toBeGreaterThan(100);
  } else {
    expect(measurements.inputs).toHaveLength(1);
    expect(measurements.inputs[0]).toMatchObject({ kind, cell: referenceHit });
    const removed = steps.reduce((count, { report }) => count + report.removedCells, 0);
    if (kind === "grenade") expect(removed).toBe(5000);
    else expect(removed).toBeGreaterThan(0);
    expect(pixels).toBeGreaterThan(100);
  }
  if (!repeatedSpheres) {
    const changed = steps.find(({ changes, report }) => pile ? changes.createdBodies > 0 : report.removedCells > 0)!;
    const frame = measurements.frames.find(item => item.changedSteps.includes(changed.report.step))!;
    const visibility = frame.shown.find(sample => sample.step === changed.report.step)!;
    expect(visibility.framesToSubmit).toBeLessThanOrEqual(2);
    expect(visibility.toDoneMs).toBeGreaterThanOrEqual(0);
  }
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
