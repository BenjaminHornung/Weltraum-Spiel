import { expect, type Page } from "@playwright/test";
import { assertDarkCover, saveProductImage, test } from "./covered-page";
import { writeFile } from "node:fs/promises";
import type { Cell, EditKind, HaufenCount, ScheduledEdit, TerrainKind, WorkerCommand } from "../../src/engine-v2/protocol";
import { installGpuTrace, readGpuTrace } from "./gpu-trace";
import { startChromeTrace } from "./chrome-trace";
import { countParityPixels, installLightParity } from "./light-parity";
import { locateEditInCompositorFrames, recordCompositorFrames, type CompositorFrame } from "./compositor-capture";
import { installMeshCounter, observeRest } from "./rest-observation";
import { installSceneFrameReadback } from "./scene-frames";
import { prepareHalfCpuWorker } from "./half-cpu";
import { recordWorkerReplay, verifyWorkerReplay } from "./replay";
import { expectRx7900Xtx } from "./rx-adapter";

const smoke = process.env.HESTIA_V2_SERIES !== "1";
const simd = process.env.HESTIA_V2_SIMD === "0" ? "0" : "1";
const fps = process.env.HESTIA_V2_FPS === "20" ? "20" : "";
const gpu = process.env.HESTIA_V2_GPU === "rx" ? "rx" : process.env.HESTIA_V2_GPU === "arc" ? "arc" : "rtx";
const gpuTrace = smoke && process.env.HESTIA_V2_GPU_TRACE === "1";
const lightProfile = (process.env.HESTIA_V2_LIGHT_PROFILE || undefined) as NonNullable<Window["__engineV2Diagnostic"]>["lightProfile"];
const gpuLoad = Number(process.env.HESTIA_V2_GPU_LOAD) || undefined;
const queueLimit = process.env.HESTIA_V2_QUEUE_LIMIT === "1" ? 1 : process.env.HESTIA_V2_QUEUE_LIMIT === "2" ? 2 : undefined;
const lightParity = process.env.HESTIA_V2_LIGHT_PARITY === "1";
const compositorCapture = process.env.HESTIA_V2_COMPOSITOR_CAPTURE === "1";
const fixedSteps = Number(process.env.HESTIA_V2_STEP_COUNT) || undefined;
const requestedRestObservation = process.env.HESTIA_V2_REST_OBSERVATION === "1";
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
const sphereSchedule: ScheduledEdit[] = repeatedSphereCells.map((cell, index) => ({ kind: "sphere", cell, step: 61 + index * 120 }));
const repeatedSpheresEndStep = sphereSchedule.at(-1)!.step + 2400;
const structureEditStep = 241;
const hallObservationSteps = 3600;
const towerCaptureTiltDegrees = 75;
const towerNearHorizontalDegrees = 89;

function clickPosition(width: number, height: number) {
  // The initial product camera projects the verified reference hit to (875, 168) at 1920 × 1080.
  const scale = height / 1080;
  return {
    x: Math.round(width / 2 - 85 * scale),
    y: Math.round(height / 2 - 372 * scale),
  };
}

async function ready(page: Page, terrain: TerrainKind, count?: HaufenCount) {
  const structure = terrain === "halle" || terrain === "turm" || terrain === "haus" || terrain === "platte";
  const settings = new URLSearchParams({ engineV2: structure ? "einsturz" : terrain, simd, gpu, measure: "1" });
  if (structure) settings.set("bauwerk", terrain);
  if (count !== undefined && count !== 200) settings.set("count", String(count));
  if (fps) settings.set("fps", fps);
  if (present !== "default") settings.set("present", present);
  await page.goto(`/?${settings}`);
  await page.waitForFunction(() => document.querySelector(".sprengplatz[data-state=ready], .sprengplatz[data-state=error]"),
    undefined, { timeout: 35_000 });
  const fatal = await page.evaluate(() => window.__engineV2?.fatal);
  expect(fatal).toBeUndefined();
  await expect(page.getByRole("status")).toBeHidden();
}

async function changedPixels(page: Page, before: Buffer, after: Buffer, region: { x: number; y: number; width: number; height: number }) {
  return page.evaluate(async ({ images, region }) => {
    const { x, y, width, height } = region;
    const canvas = document.createElement("canvas");
    canvas.width = width;
    canvas.height = height;
    const context = canvas.getContext("2d", { willReadFrequently: true })!;
    const pixels = await Promise.all(images.map(async src => {
      const img = new Image();
      img.src = `data:image/png;base64,${src}`;
      await img.decode();
      // Each read is synchronous with its draw, so both images can use the same scratch canvas.
      context.drawImage(img, x, y, width, height, 0, 0, width, height);
      return context.getImageData(0, 0, width, height).data;
    }));
    let changed = 0;
    for (let index = 0; index < pixels[0].length; index += 4) {
      const difference = Math.abs(pixels[0][index] - pixels[1][index]) +
        Math.abs(pixels[0][index + 1] - pixels[1][index + 1]) + Math.abs(pixels[0][index + 2] - pixels[1][index + 2]);
      if (difference > 24) changed++;
    }
    return changed;
  }, { images: [before.toString("base64"), after.toString("base64")], region });
}

const scenarios = [
  { kind: "sphere" }, { kind: "grenade" }, { kind: "repeat-sphere" }, { kind: "sprengplatz-unberuehrt" },
  ...([200, 400, 800] as const).map(count => ({ kind: "haufen" as const, count })),
  { kind: "halle" }, { kind: "turm" }, { kind: "platte" }, { kind: "haus" }, { kind: "haus-unbeschaedigt" }, { kind: "haus-wandloch" },
] as const;
for (const scenario of scenarios) {
const { kind } = scenario;
const count = "count" in scenario ? scenario.count : undefined;
const structureBlast = kind === "halle" || kind === "turm" || kind === "haus" || kind === "platte";
const intactHouse = kind === "haus-unbeschaedigt";
const untouchedSite = kind === "sprengplatz-unberuehrt";
const unedited = intactHouse || untouchedSite;
const houseHole = kind === "haus-wandloch";
const structure = structureBlast || intactHouse || houseHole;
const editKind: EditKind | undefined = structureBlast ? "structure-blast" : houseHole ? "house-wall-hole"
  : kind === "sphere" || kind === "grenade" ? kind : undefined;
test(`Messfall ${kind}${count ? ` ${count}` : ""}`, async ({ page, browser }, testInfo) => {
  await recordWorkerReplay(page);
  const repeatedSpheres = kind === "repeat-sphere";
  const requiredRestObservation = unedited || repeatedSpheres;
  const restObservation = requiredRestObservation || requestedRestObservation;
  const deterministicHall = kind === "halle" && !smoke;
  // Start edited structures from the same physics history in every measurement repetition.
  const scheduledStructureEdit = !smoke && (structureBlast || houseHole) ? editKind : undefined;
  const caseFixedSteps = deterministicHall ? fixedSteps ?? hallObservationSteps : fixedSteps;
  const hashStep = deterministicHall ? structureEditStep + caseFixedSteps! - 1 : undefined;
  if (repeatedSpheres && smoke) test.setTimeout(restObservation ? 210_000 : 160_000);
  if (repeatedSpheres || scheduledStructureEdit || restObservation) {
    const scheduledEdits: ScheduledEdit[] | undefined = repeatedSpheres ? sphereSchedule
      : scheduledStructureEdit === "structure-blast" || scheduledStructureEdit === "house-wall-hole"
        ? [{ kind: scheduledStructureEdit, step: structureEditStep }] : undefined;
    await page.addInitScript(settings => {
      const postMessage = Worker.prototype.postMessage;
      Worker.prototype.postMessage = function (this: Worker,
        ...args: [message: unknown, transferOrOptions?: Transferable[] | StructuredSerializeOptions]) {
        const command = args[0] as WorkerCommand | undefined;
        if (command?.type === "start" && command.measure && command.wasmUrl) {
          if (settings.restObservation) Reflect.set(window, "__engineV2ObservedWorker", this);
          args[0] = { ...command, scheduledEdits: settings.scheduledEdits, stateHashStep: settings.stateHashStep };
        }
        Reflect.apply(postMessage, this, args);
      };
    }, { scheduledEdits, stateHashStep: hashStep, restObservation });
  }
  if (restObservation) {
    await installMeshCounter(page);
    await installSceneFrameReadback(page);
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
  const terrain = intactHouse || houseHole ? "haus" : pile || structureBlast ? kind : "sprengplatz";
  const halfCpu = process.env.HESTIA_V2_WORKER_CPU_RATE === "2";
  const cpuProof = halfCpu ? await prepareHalfCpuWorker(page, browser) : undefined;
  const [, workerCpu] = await Promise.all([ready(page, terrain, count), cpuProof?.start()]);
  const adapter = await page.evaluate(() => window.__engineV2?.adapter);
  await writeFile(testInfo.outputPath("adapter.json"), JSON.stringify([{ kind, adapter }], null, 2));
  const expectedAdapter = gpu === "arc" ? { device: "0x7d51", vendor: /^(intel|0x8086)$/i, name: /Arc.*Pro 140T/i }
    : { device: "0x2db9", vendor: /^(nvidia|0x10de)$/i, name: /RTX PRO 500/i };
  expect(adapter?.isFallbackAdapter).toBe(false);
  if (gpu === "rx") {
    expectRx7900Xtx(adapter);
  } else if (!smoke || process.env.HESTIA_V2_GPU) {
    expect(adapter?.vendor).toMatch(expectedAdapter.vendor);
    expect(adapter?.device.toLowerCase()).toBe(expectedAdapter.device);
    expect(adapter?.description).toMatch(expectedAdapter.name);
  }
  if (!smoke) expect(adapter?.timestampQuery).toBe(true);

  const { width, height } = page.viewportSize()!;
  const canvasName = { haufen: "Haufen", halle: "Halle", turm: "Turm", haus: "Haus", platte: "Platte", sprengplatz: "Sprengplatz" }[terrain];
  const canvasSize = await page.getByLabel(canvasName, { exact: true })
    .evaluate(canvas => ({ width: (canvas as HTMLCanvasElement).width, height: (canvas as HTMLCanvasElement).height }));
  expect(canvasSize).toEqual({ width, height });
  const position = structure ? { x: width / 2, y: height / 2 } : clickPosition(width, height);
  const stopCapture = compositorCapture && !pile && !structure && !repeatedSpheres && !unedited
    ? await recordCompositorFrames(page) : undefined;
  let compositorFrames: CompositorFrame[] | undefined;
  let before: Buffer | undefined;
  if (!pile && !repeatedSpheres) {
    if (kind === "sphere") {
      await page.keyboard.press("x");
      await page.keyboard.press("x");
      await expect(page.getByRole("button", { name: "Kugelexplosion" })).toBeVisible();
    }
    before = await saveProductImage(page, testInfo.outputPath(`${kind}-before.png`));
    const capturedAt = await page.evaluate(() => window.__engineV2!.frames.length);
    await page.waitForFunction(count => (window.__engineV2?.frames.length ?? 0) >= count, capturedAt + (smoke ? 3 : 30));
    if (scheduledStructureEdit) expect(await page.evaluate(edit => window.__engineV2!.steps.some(({ edits }) =>
      edits.includes(edit)), scheduledStructureEdit)).toBe(false);
  }

  const minimumSteps = untouchedSite ? 120 : smoke ? (kind === "turm" ? 360 : kind === "grenade" || structure ? 240 : 90)
    : intactHouse ? 3600 : pile ? 1800 : structure ? 1200 : 300;
  const minimumObservationMs = intactHouse && !smoke ? 60_000 : 0;
  const maxObservationMs = smoke ? (repeatedSpheres ? 120_000 : pile ? 45_000 : 25_000) : 210_000;
  let observation;
  let duringCapture: { shownStep: number; requestedAt: number; finishedAt: number } | undefined;
  try {
    if (structureBlast) {
      if (!scheduledStructureEdit) await page.getByRole("button", { name: kind === "haus" ? "Erdgeschossseite sprengen" : "Explosion auslösen" }).click();
      const captureFrame = await page.waitForFunction(({ kind, towerCaptureTiltDegrees }) => {
        const probe = window.__engineV2!;
        if (probe.fatal) throw new Error(probe.fatal);
        const anchor = kind === "turm" ? probe.steps.find(({ report }) => (report.towerTiltDegrees ?? 0) >= towerCaptureTiltDegrees)
          : kind === "haus" || kind === "platte" ? probe.steps.find(({ report }) => report.movingBodies > 0)
          : probe.steps.find(({ report }) => report.impactBodyFragments > 0);
        const frame = probe.frames.slice(-3).reverse().find(({ completedAt }) => completedAt !== undefined);
        return anchor && frame && frame.step >= anchor.report.step ? frame.step : false;
      }, { kind, towerCaptureTiltDegrees }, { polling: 20, timeout: smoke ? 18_000 : 60_000 });
      const shownStep = await captureFrame.jsonValue() as number;
      const requestedAt = await page.evaluate(() => performance.timeOrigin + performance.now());
      await saveProductImage(page, testInfo.outputPath(`${kind}-during.png`));
      const finishedAt = await page.evaluate(() => performance.timeOrigin + performance.now());
      duringCapture = { shownStep, requestedAt, finishedAt };
    } else if (houseHole && !scheduledStructureEdit) {
      await page.getByRole("button", { name: "Wandloch sprengen" }).click();
    } else if (!pile && !repeatedSpheres && !unedited && !houseHole) {
      await page.getByLabel("Sprengplatz", { exact: true }).click({ position });
    }
    const end = await page.waitForFunction(({ kind, structure, unedited, editKind, count, minimumSteps,
      minimumObservationMs, maxObservationMs, smoke, endStep, fixedSteps }) => {
      const probe = window.__engineV2!;
      if (probe.fatal) throw new Error(probe.fatal);
      const start = kind === "haufen" || unedited || endStep !== undefined ? probe.steps[0] :
        probe.steps.find(sample => editKind !== undefined && sample.edits.includes(editKind));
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
      const observed = stepCount >= minimumSteps && elapsedMs >= minimumObservationMs;
      const spawned = count === undefined || last.report.spawnedHaufenBodies === count;
      const quiet = stepCount >= 120 && probe.steps.slice(-120).every(({ report }) => report.movingBodies === 0 &&
        report.generationPending === 0 && report.connectivityPending === 0 &&
        report.releaseQueueLength === 0 && report.impactPending === 0);
      const longScene = kind === "haufen" || structure;
      const fullSeconds = probe.timeScale.slice(-3);
      const realTime = fullSeconds.length === 3 && fullSeconds.every(sample => sample.steps >= 59);
      const recovered = !longScene || unedited || smoke || (quiet && realTime);
      if (elapsedMs >= maxObservationMs || (observed && spawned && recovered)) {
        return { firstStep: start.report.step, stepCount, settled: longScene ? spawned && quiet : null,
          observationLimitReached: elapsedMs >= maxObservationMs };
      }
      return false;
    }, { kind, structure, unedited, editKind, count, minimumSteps, minimumObservationMs, maxObservationMs, smoke, fixedSteps: caseFixedSteps,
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
  const { firstStep, stepCount } = observation;
  if (scheduledStructureEdit) expect(firstStep).toBe(structureEditStep);
  const after = await saveProductImage(page, testInfo.outputPath(pile ? "haufen.png" : `${kind}-after.png`));
  // A collapsing building can leave the center crop entirely. Exclude the controls from the wider comparison.
  const controls = structure ? await page.locator(".sprengplatz-controls").boundingBox() : undefined;
  const belowControls = controls ? Math.ceil(controls.y + controls.height) : 0;
  const region = structure ? { x: 0, y: belowControls, width, height: height - belowControls }
    : { x: position.x - 60, y: position.y - 60, width: 120, height: 120 };
  const pixels = before ? await changedPixels(page, before, after, region) : null;
  if (process.env.HESTIA_V2_DARK_COVER === "1") await assertDarkCover(page);
  const parity = lightParity ? await countParityPixels(page, after) : undefined;
  const rest = restObservation ? await observeRest(page, [testInfo.outputPath(`${kind}-ruhe-1.png`),
    testInfo.outputPath(`${kind}-ruhe-2.png`)]) : undefined;
  const measurements = await page.evaluate(() => window.__engineV2!);
  const pageVisibility = await page.evaluate(() => Reflect.get(window, "__hestiaTestVisibility"));
  if (fps && present !== "standard") expect(measurements.repeatedPresents?.length).toBeGreaterThan(0);
  if (gpuTrace || pauseVariant) await writeFile(testInfo.outputPath("gpu-trace.json"), JSON.stringify(await readGpuTrace(page), null, 2));
  const steps = measurements.steps.filter(({ report }) => report.step >= firstStep && report.step < firstStep + stepCount);
  const impact = structureBlast ? steps.find(({ report }) => report.impactBodyFragments > 0) : undefined;
  const plateHeights = kind === "platte" ? steps.flatMap(({ report }) => report.plateHeightM ?? []) : [];
  const plateDropM = plateHeights.length ? plateHeights[0] - Math.min(...plateHeights) : undefined;
  const nearHorizontal = kind === "turm" ? steps.find(({ report }) =>
    (report.towerTiltDegrees ?? 0) >= towerNearHorizontalDegrees) : undefined;
  const duringCollapse = duringCapture && { ...duringCapture, impactStep: impact?.report.step,
    nearHorizontalStep: nearHorizontal?.report.step };
  const compositor = compositorFrames && await locateEditInCompositorFrames(page, compositorFrames,
    steps[0].endedAt, position);
  // Save evidence before assertions so an acceptance miss retains its trace.
  await writeFile(testInfo.outputPath("browser.json"), JSON.stringify({ browser: browser.version(), simd, fps, gpu, present, pauseVariant,
    lightProfile, gpuLoad, queueLimit, canvasSize, pageVisibility, parity, compositor,
    workerCpu: cpuProof ? await cpuProof.finish(workerCpu!) : undefined,
    runs: [{ kind, count, ...observation, duringCollapse, plateDropM,
      sphereSchedule: repeatedSpheres ? sphereSchedule : undefined,
      stationaryRefreshMs: refresh, measurements, changedPixels: pixels, rest }] }, null, 2));

  const staticRest = rest?.continuousRest && rest.pageVisible && rest.seconds.every(second => second.poseSamples === second.steps &&
    second.maxTranslationPerStepMm === 0 && second.maxRotationPerStepDegrees === 0 && second.bodyMembershipChanges === 0 &&
    second.blockMessages === 0 && second.meshBuilds === 0);
  if (smoke && requiredRestObservation) expect(staticRest, "complete quiet window for the light comparison").toBe(true);
  if (rest && staticRest) {
    expect(rest.pixels.comparisons.map(sample => sample.changed), "unchanged scene across all four light phases")
      .toEqual([0, 0, 0, 0]);
  }
  if (compositor) expect(compositor.framesToChange, "edit visible in a compositor capture").not.toBeNull();
  if (parity) {
    expect(parity.mismatches, "pixels where the BVH and the linear scan disagree").toBe(0);
    expect(parity.bodyHits, "pixels with a body occluder in the linear scan").toBeGreaterThan(0);
  }
  expect(steps).toHaveLength(stepCount);
  expect(measurements.queueLimit).toBe(queueLimit ?? 2);
  if (caseFixedSteps !== undefined) expect(stepCount).toBe(caseFixedSteps);
  if (!unedited && !houseHole) expect(steps.some(({ report }) => report.movingBodies > 0)).toBe(true);
  expect(steps.every(({ report }) => Number.isFinite(report.maxTerrainPenetrationM) && report.maxTerrainPenetrationM >= 0)).toBe(true);
  if (structure && smoke) expect(Math.max(...steps.map(({ report }) => report.maxTerrainPenetrationM))).toBeLessThanOrEqual(0.25);
  expect(steps.every(({ report }) => Number.isFinite(report.workUnits) && report.workBudgetUnits > 0)).toBe(true);
  expect(steps.every(({ report, changes }) => changes.removedBodies >= report.returnedBodies + report.escapedDebrisBodies &&
    (!report.returnTransfers.some(transfer => transfer.terrainCells > 0) || changes.blocks > 0))).toBe(true);
  expect(steps.every(({ report }) => report.initialCells === report.terrainCells + report.bodyCells + report.particleCells +
    report.directRemovedCellsTotal + report.implicitLostCellsTotal + report.unspawnedCells)).toBe(true);
  expect(steps.every(({ report }) => Math.abs(report.initialMassKg - report.terrainMassKg - report.bodyMassKg -
    report.particleMassKg - report.directRemovedMassKg - report.implicitLostMassKg - report.unspawnedMassKg) <= report.initialMassKg * 1e-6)).toBe(true);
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
    for (const [index, { step }] of sphereSchedule.entries()) {
      const next = sphereSchedule[index + 1]?.step ?? repeatedSpheresEndStep + 1;
      const reports = steps.filter(sample => sample.report.step >= step && sample.report.step < next).map(sample => sample.report);
      expect(reports.some(report => report.removedCells > 0), `Removal after sphere offered at step ${step}`).toBe(true);
      expect(reports.at(-1), `Completed sphere offered at step ${step}`).toMatchObject({ editsWaiting: 0, editsInProgress: 0 });
    }
    expect(steps.at(-1)!.report.step).toBe(repeatedSpheresEndStep);
    expect(steps.every(({ report }) => [report.bodyCount, report.releaseWaitMaxSteps, report.releaseWaitMeanSteps,
      report.oldestQueuedWaitSteps, report.overloadParticleFragments, report.escapedDebrisBodies,
      report.escapedDebrisCells].every(Number.isFinite))).toBe(true);
    const last = steps.at(-1)!.report;
    expect(last.fragmentCellsTotal).toBeGreaterThan(0);
    expect(last.fragmentParticleCellsTotal).toBeGreaterThanOrEqual(0);
    expect(last.fragmentParticleCellsTotal).toBeLessThanOrEqual(last.fragmentCellsTotal);
    expect(steps.every(({ report }) => report.returnTransfers.length === report.returnedBodies)).toBe(true);
    const returns = steps.flatMap(({ report }) => report.returnTransfers);
    expect(returns).toHaveLength(last.returnStats.bodies);
    expect(returns.filter(transfer => transfer.terrainCells > 0)).toHaveLength(last.returnStats.terrainBodies);
    expect(returns.every(transfer => transfer.beforeCells === transfer.terrainCells + transfer.particleCells + transfer.removedCells &&
      Math.abs(transfer.beforeMassKg - transfer.terrainMassKg - transfer.particleMassKg - transfer.removedMassKg) <=
        transfer.beforeMassKg * 1e-6)).toBe(true);
    if (smoke) {
      expect(last.releaseQueueLength).toBe(0);
      expect(last.bodyCount).toBeLessThan(Math.max(...steps.map(({ report }) => report.bodyCount)));
    }
  } else if (unedited) {
    expect(measurements.inputs).toHaveLength(0);
    expect(observation.observationLimitReached).toBe(false);
    expect(steps.at(-1)!.endedAt - steps[0].startedAt).toBeGreaterThanOrEqual(minimumObservationMs);
    expect(steps.every(({ report }) => report.terrainCells === report.initialCells && report.bodyCount === 0 &&
      report.stabilityReleasedCells === 0)).toBe(true);
  } else if (houseHole) {
    expect(measurements.inputs.map(input => input.kind)).toEqual(scheduledStructureEdit ? [] : ["house-wall-hole"]);
    expect(steps.reduce((sum, { report }) => sum + report.removedCells, 0)).toBe(72);
    expect(steps.every(({ report }) => report.stabilityReleasedCells === 0 && report.movingBodies === 0)).toBe(true);
  } else if (structureBlast) {
    expect(measurements.inputs.map(input => input.kind)).toEqual(scheduledStructureEdit ? [] : ["structure-blast"]);
    if (deterministicHall) {
      expect(steps.at(-1)!.report.stateHash).toMatch(/^[0-9a-f]{16}$/i);
    }
    const removed = steps.reduce((sum, { report }) => sum + report.removedCells, 0);
    if (kind === "haus") {
      expect(removed).toBeGreaterThan(0);
      expect(steps.some(({ report }) => report.stabilityReleasedCells > 0)).toBe(true);
    } else if (kind === "platte") {
      expect(removed).toBe(144);
      expect(steps.every(({ report }) => report.impactBodyFragments === 0 && report.impactBodyCells === 0 &&
        report.impactTerrainCells === 0 && report.particleCells === 0)).toBe(true);
      const plate = steps.filter(({ report }) => report.bodyCount > 0);
      expect(plate.length).toBeGreaterThan(0);
      expect(plate.every(({ report }) => report.bodyCount === 1 && report.bodyCells === 100352)).toBe(true);
      expect(steps.at(-1)!.report.bodyCells).toBe(100352);
      expect(plateDropM).toBeGreaterThan(0.49);
      expect(plateDropM).toBeLessThan(0.53);
    } else {
      expect(removed).toBe(kind === "halle" ? 1152 : 4608);
      expect(impact).toBeDefined();
      expect(steps.some(({ report }) => report.impactTerrainCells > 0)).toBe(true);
    }
    expect(duringCollapse).toBeDefined();
    if (kind === "turm") {
      expect(nearHorizontal, "intact tower reaches a near-horizontal pose").toBeDefined();
      expect(impact!.report.step).toBeGreaterThan(nearHorizontal!.report.step);
      expect(steps.find(({ report }) => report.step === duringCapture!.shownStep)?.report.bodyCount).toBe(1);
      expect(duringCapture!.finishedAt, "tower screenshot completed before the intact tower reaches 89 degrees")
        .toBeLessThan(nearHorizontal!.startedAt);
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
  if (!repeatedSpheres && !unedited) {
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
  testInfo.setTimeout(testInfo.timeout + 120_000);
  await verifyWorkerReplay(page, testInfo);
});
}

test("Bisherige Startpfade und Messschalter", async ({ page }, testInfo) => {
  test.skip(!smoke, "Bestehende Routen gehören zum Funktions-Smoke.");
  await page.goto("/");
  await expect(page.locator("body")).toHaveAttribute("data-graphics-settings-ready", "true");
  await expect(page.locator("#debug-scene")).toBeVisible();
  await saveProductImage(page, testInfo.outputPath("normal.png"), "#debug-scene");
  await page.goto("/?hestiaPrototype=1");
  await expect(page.locator("body")).toHaveAttribute("data-hestia-prototype-state", "Ready", { timeout: 30_000 });
  await saveProductImage(page, testInfo.outputPath("hestia-prototype.png"), "#debug-scene");
  await page.goto("/?surfaceLab=1");
  await expect(page.locator("body")).toHaveAttribute("data-surface-lab-state", "Ready", { timeout: 30_000 });
  await saveProductImage(page, testInfo.outputPath("surface-lab.png"), "#debug-scene");
  await page.goto("/?engineV2=sprengplatz");
  await expect(page.locator(".sprengplatz")).toHaveAttribute("data-state", "ready", { timeout: 35_000 });
  expect(await page.evaluate(() => "__engineV2" in window)).toBe(false);
});
