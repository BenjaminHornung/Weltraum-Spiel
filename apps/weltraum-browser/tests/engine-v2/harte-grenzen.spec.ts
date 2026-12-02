import { expect, test, type Page } from "@playwright/test";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";
import { cityCases, cityScheduledEdits, type CityCaseId } from "../../src/engine-v2/stadtblock/faelle";
import type { ImplicitLoss, ScheduledEdit, StepReport } from "../../src/engine-v2/protocol";
import type { EngineReplay } from "../../src/engine-v2/simulation.worker";
import { expectRx7900Xtx } from "./rx-adapter";
import { summarizeCityRun } from "./city/cityRunMetrics";

type Edit = ScheduledEdit & { radius?: number; impulse?: number };
type CoreReport = Omit<StepReport, "implicitLostCellsTotal" | "implicitLostMassKg" | "implicitLosses"> & {
  replay?: EngineReplay; workAvailableUnits: number;
  activeBodiesBeforePhysics: number;
  implicitLostCellsTotal?: number; implicitLostMassKg?: number;
  implicitLosses?: ImplicitLoss[];
  editsOffered?: number; editsAccepted?: number; editsWaiting?: number; editsInProgress?: number; oldestEditWaitSteps?: number;
  [field: string]: unknown;
};
interface Fixture {
  id: string;
  route: string;
  steps: number;
  edits: Edit[];
  city?: CityCaseId;
}

const fixtures: Fixture[] = Object.keys(cityCases).map(key => {
  const city = key as CityCaseId;
  return { id: city, city, route: `engineV2=stadtblock&stadtfall=${city}&stadtschritt=hand`,
    steps: cityCases[city].steps, edits: cityScheduledEdits(city) };
});
const hall = "engineV2=einsturz&bauwerk=halle";
fixtures.push(
  { id: "hall-spheres", route: hall, steps: 1800, edits: Array.from({ length: 120 }, (_, i) =>
    ({ step: 1 + 10 * i, kind: "sphere", cell: [28 + 9 * (i % 12), 37, 12 + 10 * Math.floor(i / 12)], radius: 5, impulse: 2 })) },
  { id: "hall-roof-cuts", route: hall, steps: 600, edits: Array.from({ length: 600 }, (_, i) =>
    ({ step: 1 + i, kind: "cut", cell: [24 + 4 * (i % 28), 34 + 4 * (Math.floor(i / 28) % 2), 8 + 8 * Math.floor(i / 56)] })) },
  { id: "hall-roof", route: hall, steps: 240, edits: [{ step: 1, kind: "structure-blast" }] },
  { id: "sphere-burst", route: hall, steps: 600, edits: Array.from({ length: 20 }, (_, i) =>
    ({ step: 1, kind: "sphere", cell: [28 + 9 * (i % 12), 37, 12 + 10 * Math.floor(i / 12)], radius: 16, impulse: 2 })) },
  { id: "haufen800", route: "engineV2=haufen&count=800", steps: 3600, edits: [] },
);

const out = process.env.HESTIA_LIMITS_OUT;
const preview = process.env.HESTIA_LIMITS_PREVIEW_DIR ?? fileURLToPath(new URL("../../dist", import.meta.url));
const profile = process.env.HESTIA_LIMITS_PROFILE ?? "candidate";
if (profile !== "base" && profile !== "candidate") throw new Error("Bad HESTIA_LIMITS_PROFILE");
const baseHashes: Record<string, string> = {
  scalar: "2cb91789af37d53d579421a374f606aae24b4c9e045254d395324484e5cf8c3c",
  simd: "af3145fff8c61a88f9f247694200ed38ad5350edbd01028a098275bea06458fc",
  "threaded-scalar": "de6b5cfb9bf540dd88c6af8085faa283791266f329922b3244419415b3fe7ca7",
  "threaded-simd": "33c54fc83906fef34da3fe1577b1a3da29363b086303c55dc9985b85cc7aa1e4",
};
const phases = ["generateMs", "applyMs", "connectivityMs", "stabilityMs", "formationMs", "rapierTransferMs",
  "directEditsMs", "damageMs", "searchSetupMs", "queueDisconnectedMs", "invalidateReleasesMs", "releaseMs",
  "releaseColliderMs", "releasePrepareMs", "returnMs", "returnColliderMs", "impactBodyPlanningMs",
  "impactBodyTransferMs", "physicsStepMs", "physicsSweepMs", "impactObservationMs", "penetrationCheckMs"];

async function advance(page: Page, count: number, target: number, capture = false) {
  await page.evaluate(({ count, target, capture }) => new Promise<void>((resolve, reject) => {
    const probe = window.__engineV2!;
    if (capture) (Reflect.get(window, "__limitsCapture") as () => void)();
    const next = Reflect.get(window, "__limitsStep") as () => void;
    for (let i = 0; i < count; i++) next();
    const check = () => {
      if (probe.fatal) reject(new Error(probe.fatal));
      else if ((probe.steps.at(-1)?.report.step ?? 0) >= target) resolve();
      else setTimeout(check, 4);
    };
    check();
  }), { count, target, capture });
}

for (const fixture of fixtures) for (const threads of [0, 6] as const) for (const simd of [false, true]) {
  if (profile === "base" && !(threads === 6 && simd && ["F4", "hall-spheres", "hall-roof"].includes(fixture.id))) continue;
  const lane = `${simd ? "simd" : "scalar"}-${threads}t`;
  test(`${fixture.id} ${lane}`, async ({ page, browser }, testInfo) => {
    if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
    const folder = join(out, fixture.id);
    await mkdir(folder, { recursive: true });
    const name = `${lane}-${testInfo.repeatEachIndex + 1}`;
    const variant = `${threads ? "threaded-" : ""}${simd ? "simd" : "scalar"}`;
    const wasm = await readFile(join(preview, "engine-v2", variant, "hestia_core_bg.wasm"));
    const expectedWasmSha256 = createHash("sha256").update(wasm).digest("hex");
    const begin = new Date().toISOString();
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(String(error)));
    await page.addInitScript(({ city, edits, steps }) => {
      // Only the test controls delivery of the fixed input schedule and the simulation clock.
      const post = Worker.prototype.postMessage;
      Worker.prototype.postMessage = function (message, ...options: unknown[]) {
        if (message?.type === "start" && message.measure && "wasmUrl" in message) {
          if (!city) message = { ...message, scheduledEdits: edits, stateHashStep: steps, manualSteps: true };
          Reflect.set(window, "__limitsStep", () => post.call(this, { type: "advance-step" }));
          Reflect.set(window, "__limitsCapture", () => post.call(this, { type: "capture-replay" }));
        }
        return Reflect.apply(post, this, [message, ...options]);
      };
    }, { city: fixture.city, edits: fixture.edits, steps: fixture.steps });
    await page.goto(`/?${fixture.route}&measure=1&simd=${Number(simd)}&kernThreads=${threads}`);
    await page.bringToFront();
    await page.waitForFunction(() => document.querySelector(".sprengplatz[data-state=ready], .sprengplatz[data-state=error]"),
      undefined, { timeout: 120_000 });
    const start = await page.evaluate(() => ({
      adapter: window.__engineV2?.adapter, core: window.__engineV2?.core, fatal: window.__engineV2?.fatal,
      visible: document.visibilityState === "visible", crossOriginIsolated: self.crossOriginIsolated,
    }));
    expect(start.fatal).toBeUndefined();
    expectRx7900Xtx(start.adapter);
    expect(start.adapter?.timestampQuery).toBe(true);
    expect(start).toMatchObject({ visible: true, crossOriginIsolated: true, core: { simd, threads, reason: "address" } });
    let target = 0;
    const pictureSteps: number[] = [];
    async function picture(step: number) {
      if (testInfo.repeatEachIndex !== 0 || !simd || threads !== 6) return;
      await page.waitForFunction(step => window.__engineV2!.frames.some(frame => frame.step === step && frame.gpu),
        step, { timeout: 20_000 });
      await writeFile(join(folder, `${name}-step-${step}.png`), await page.screenshot(), { flag: "wx" });
      pictureSteps.push(step);
    }

    const initialPictureStep = fixture.edits[0]?.step ? fixture.edits[0].step - 1 : 0;
    if (initialPictureStep) {
      await advance(page, initialPictureStep, initialPictureStep);
      target = initialPictureStep;
    }
    await picture(target);
    const damagePictureStep = (fixture.edits[0]?.step ?? 1) + 119;
    async function advanceTo(step: number) {
      while (target < step) {
        const count = Math.min(30, step - target);
        target += count;
        await advance(page, count, target);
      }
    }
    await advanceTo(damagePictureStep);
    await picture(damagePictureStep);
    await advanceTo(fixture.steps);
    if (fixture.city === "F4") {
      while (target < cityCases.F4.limitSteps) {
        const quiet = await page.evaluate(() => {
          const row = window.__engineV2!.steps.at(-1)!.report;
          return row.activeBodies === 0 && row.releaseQueueLength === 0;
        });
        if (quiet) break;
        await advanceTo(Math.min(target + 30, cityCases.F4.limitSteps));
      }
      await advance(page, 1, ++target, true);
    }
    await page.waitForFunction(step => window.__engineV2!.frames.some(frame => frame.step === step && frame.gpu),
      target, { timeout: 20_000 });
    const finishedAt = new Date().toISOString();
    const data = await page.evaluate(() => {
      const { steps, frames, fatal } = window.__engineV2!;
      return { steps, fatal, frames: frames.map(({ frame, step, gpu, completedAt }) =>
        ({ frame, step, frameMs: gpu?.frameMs ?? null, gpu, completedAt })) };
    });
    await picture(target);
    const rows = data.steps.map(({ report }) => report as CoreReport);
    const last = rows.at(-1)!;
    const fixed = rows[fixture.steps - 1];
    const phaseSamples = Object.fromEntries([...new Set(rows.flatMap(row =>
      Object.keys(row).filter(key => key !== "totalMs" && /Ms$/.test(key))))].sort().map(key => [key, rows.map(row => row[key])]));
    const phaseMax = Object.fromEntries(Object.entries(phaseSamples).map(([field, values]) =>
      [field, values.reduce<number>((max, value) => Math.max(max, Number(value)), 0)]));
    let eventCells = 0, eventMassKg = 0;
    const balance = rows.map(row => {
      for (const event of row.implicitLosses ?? []) {
        eventCells += event.cellCount;
        eventMassKg += event.massKg;
      }
      const implicitCells = row.implicitLostCellsTotal ?? 0;
      const implicitMassKg = row.implicitLostMassKg ?? 0;
      const cells = row.initialCells - row.terrainCells - row.bodyCells - row.particleCells
        - row.directRemovedCellsTotal - row.unspawnedCells - implicitCells;
      const massKg = row.initialMassKg - row.terrainMassKg - row.bodyMassKg - row.particleMassKg
        - row.directRemovedMassKg - row.unspawnedMassKg - implicitMassKg;
      return { step: row.step, cells, massKg, eventCells: implicitCells - eventCells, eventMassKg: implicitMassKg - eventMassKg };
    });
    const violations = balance.filter(row => row.cells !== 0 || row.eventCells !== 0 ||
      [row.massKg, row.eventMassKg].some(kg => !Number.isFinite(kg) || Math.abs(kg) > 0.000001));
    const lossProtocolErrors = rows.filter(row => profile === "candidate" && (
      !Number.isSafeInteger(row.implicitLostCellsTotal) || !Number.isFinite(row.implicitLostMassKg)
      || !Array.isArray(row.implicitLosses) || row.implicitLosses.some(event =>
        !["returnRemnant", "belowFloor"].includes(event.reason) || !Number.isSafeInteger(event.bodyId)
        || !Array.isArray(event.positionM) || event.positionM.length !== 3 || !event.positionM.every(Number.isFinite)
        || !Number.isSafeInteger(event.materialId) || !Number.isSafeInteger(event.cellCount)
        || event.cellCount <= 0 || !Number.isFinite(event.massKg) || event.massKg <= 0))).map(row => row.step);
    const colliderUnitViolations = rows.filter(row => profile === "candidate" && (
      ![row.returnColliderWorkUnits, row.returnColliderOperations, row.returnColliderFullOperations,
        row.returnWorkUnits].every(value => Number.isSafeInteger(value) && value >= 0)
      || row.returnColliderFullOperations > row.returnColliderOperations
      || 650 * row.returnColliderFullOperations > row.returnColliderWorkUnits
      || row.returnColliderWorkUnits > row.returnWorkUnits || row.returnWorkUnits > row.workUnits
    )).map(row => row.step);
    const unitViolations = rows.filter(row => !Number.isSafeInteger(row.workUnits) || !Number.isSafeInteger(row.workAvailableUnits) ||
      row.workUnits < 0 || row.workUnits > row.workAvailableUnits || row.workAvailableUnits > 6000)
      .map(({ step, workUnits, workAvailableUnits }) => ({ step, workUnits, workAvailableUnits }));
    let timing, timingError;
    try {
      // The integration-base binary predates the explicit loss stock.
      timing = summarizeCityRun(rows.map(row => ({
        ...row, implicitLostCellsTotal: row.implicitLostCellsTotal ?? 0,
      })), data.frames.filter(frame => frame.step > 0), target, fixture.city ? 2_946_022 : rows[0].initialCells);
    } catch (error) {
      timingError = String(error);
    }
    const worst = timing?.worstSimulatedSecond;
    const worstAverageMs = worst ? worst.totalCoreMs / 60 : null;
    const inputStep = fixture.edits[0]?.step ?? 0;
    const firstMovement = rows.find(row => row.step >= inputStep && row.movingBodies > 0)?.step ?? null;
    const effectSteps = inputStep ? {
      input: inputStep,
      firstRemoval: rows.find(row => row.step >= inputStep && row.removedCells > 0)?.step ?? null,
      firstRelease: rows.find(row => row.step >= inputStep && row.releasedBodies > 0)?.step ?? null,
      firstBurstDrain: fixture.id === "sphere-burst" ? rows.find(row => row.step >= inputStep &&
        row.editsWaiting === 0 && row.editsInProgress === 0)?.step ?? null : null,
    } : undefined;
    const fraction = (row: CoreReport) => ({
      fragmentCells: row.fragmentCellsTotal, fragmentParticleCells: row.fragmentParticleCellsTotal,
      fragmentShare: row.fragmentCellsTotal ? row.fragmentParticleCellsTotal / row.fragmentCellsTotal : null,
      particleCells: row.particleCells, initialCells: row.initialCells, presentParticleShare: row.particleCells / row.initialCells,
    });
    const phaseErrors = [...new Set([...phases, ...Object.keys(phaseSamples)])]
      .filter(field => !phaseSamples[field] || phaseSamples[field].some(value =>
      typeof value !== "number" || !Number.isFinite(value) || value < 0));
    let offered = 0, accepted = 0;
    const admissionErrors = rows.filter(row => {
      if (profile === "base") return false;
      const { editsOffered, editsAccepted, editsWaiting, editsInProgress } = row;
      if (editsOffered === undefined || editsAccepted === undefined || editsWaiting === undefined || editsInProgress === undefined ||
        [editsOffered, editsAccepted, editsWaiting, editsInProgress].some(count => !Number.isSafeInteger(count) || count < 0)) return true;
      offered += editsOffered;
      accepted += editsAccepted;
      // Accepted includes the single in-progress edit. Terrain impacts share the offer queue.
      return offered !== accepted + editsWaiting || editsInProgress > 1;
    }).map(row => row.step);
    const editAdmission = profile === "candidate" ? {
      offered, accepted, admissionErrors,
      external: data.steps.reduce((total, sample) => total + sample.edits.length, 0),
      firstStepOffered: rows[0].editsOffered,
      peakWaiting: Math.max(...rows.map(row => row.editsWaiting ?? 0)),
      endWaiting: last.editsWaiting,
      endInProgress: last.editsInProgress,
      oldestWaitSteps: Math.max(...rows.map(row => row.oldestEditWaitSteps ?? 0)),
    } : undefined;
    const summary = {
      profile, fixture: fixture.id, lane, repeat: testInfo.repeatEachIndex + 1, begin, finishedAt,
      chrome: browser.version(), viewport: page.viewportSize(), route: page.url(), ...start,
      mode: "manual steps batched up to 30 through the product worker, rendered with the product WebGPU path",
      pictureSteps, expectedInputs: fixture.edits.length, editAdmission, expectedWasmSha256,
      fixedReplay: fixed.replay, endReplay: last.replay,
      timing, timingError, phaseErrors, phaseMax, worstAverageMs,
      checks: { worstAverageLe8: simd && threads === 6 && ["F4", "hall-spheres", "hall-roof-cuts"].includes(fixture.id)
        ? worstAverageMs !== null && worstAverageMs <= 8 : null,
        cellAndMassBalance: violations.length === 0 && lossProtocolErrors.length === 0,
        workBudget: unitViolations.length === 0 && colliderUnitViolations.length === 0 },
      longSteps: rows.filter(row => row.totalMs > 16.7).map(row => ({
        step: row.step, totalMs: row.totalMs, phases: Object.fromEntries(Object.keys(phaseSamples).map(key => [key, row[key]])),
      })),
      workUnitsMax: Math.max(...rows.map(row => row.workUnits)), unitViolations, colliderUnitViolations, violations, lossProtocolErrors,
      eventCells, eventMassKg,
      peakResidentBodies: Math.max(...rows.map(row => row.bodyCount)),
      peakAwakeBodies: Math.max(...rows.map(row => Math.max(row.activeBodies, row.activeBodiesBeforePhysics))),
      peakPendingImpactCells: Math.max(...rows.map(row => row.pendingImpactCells ?? 0)),
      spawnedHaufenBodies: last.spawnedHaufenBodies,
      effectSteps,
      firstMovement, firstMovementDelaySteps: firstMovement === null ? null : firstMovement - inputStep,
      particleFractionFixed: fraction(fixed), particleFractionEnd: fraction(last), errors, fatal: data.fatal,
    };
    await writeFile(join(folder, `${name}.steps.json.gz`), gzipSync(JSON.stringify({ ...data, balance })), { flag: "wx" });
    await writeFile(join(folder, `${name}.json`), JSON.stringify(summary, null, 2) + "\n", { flag: "wx" });
    expect(errors).toEqual([]);
    expect(data.fatal).toBeUndefined();
    expect(timingError).toBeUndefined();
    expect(phaseErrors).toEqual([]);
    expect(timing?.gpuMs?.p50).toBeGreaterThan(0);
    expect(last.replay?.commands).toEqual(fixture.edits);
    expect(last.replay?.stateHash).toMatch(/^[a-f0-9]{16}$/);
    expect(last.replay?.wasmSha256).toBe(expectedWasmSha256);
    if (fixture.id === "haufen800") {
      expect(last.replay?.haufenCount).toBe(800);
      expect(last.replay?.workLimits.activeLimit).toBe(800);
      expect(summary.spawnedHaufenBodies).toBe(800);
    }
    if (profile === "base") expect(last.replay?.wasmSha256).toBe(baseHashes[variant]);
    else {
      expect(last.replay?.wasmSha256).not.toBe(baseHashes[variant]);
      expect.soft(summary.checks.workBudget, "G3 Arbeitsgrenze je Schritt").toBe(true);
      expect.soft(summary.checks.cellAndMassBalance, "G4 Zell-, Massen- und Ereignisbilanz je Schritt").toBe(true);
      expect.soft(admissionErrors, "A1 Warteschlange je Schritt vollständig gebucht").toEqual([]);
      if (summary.checks.worstAverageLe8 !== null) {
        expect.soft(summary.checks.worstAverageLe8, "G2 schlechteste Sekunde höchstens 8 ms je Schritt").toBe(true);
      }
      if (fixture.id === "sphere-burst") {
        expect.soft(editAdmission, "A1 alle 20 Eingaben ohne Verlust").toMatchObject({
          external: 20, firstStepOffered: 20, endWaiting: 0, endInProgress: 0,
        });
      }
      if (testInfo.repeatEachIndex > 0) {
        const previous: typeof summary = JSON.parse(await readFile(join(folder, `${lane}-1.json`), "utf8"));
        expect(last.replay).toEqual(previous.endReplay);
      }
    }
  });
}
