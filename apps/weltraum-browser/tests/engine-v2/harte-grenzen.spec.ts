import { expect, test, type Page } from "@playwright/test";
import { createHash } from "node:crypto";
import { access, mkdir, readFile, writeFile } from "node:fs/promises";
import { delimiter, join } from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";
import { cityCases, cityRestSteps, cityScheduledEdits, type CityCaseId } from "../../src/engine-v2/stadtblock/faelle";
import { blockBytes, blockSize, type Cell, type ImplicitLoss, type ScheduledEdit,
  type StepReport, type WorkerUpdate } from "../../src/engine-v2/protocol";
import type { EngineReplay } from "../../src/engine-v2/simulation.worker";
import { expectRx7900Xtx } from "./rx-adapter";
import { summarizeCityRun } from "./city/cityRunMetrics";
import { auditMaterials, auditProgress, auditSchuttStep, isSchuttQuiet, quietFields, stockSummary, timingSummary } from "./schutt-audit.mjs";
import { collectSchuttCheckpoints, collectSchuttSteps } from "./schutt-readback";

type Edit = ScheduledEdit & { radius?: number; impulse?: number };
type CoreReport = Omit<StepReport, "implicitLostCellsTotal" | "implicitLostMassKg" | "implicitLosses"> & {
  replay?: EngineReplay; workAvailableUnits: number;
  activeBodiesBeforePhysics: number;
  physicsSubsteps: number;
  detachedWaitingCells?: number; detachedWaitingParts?: number;
  detachedWaitingCountsExact?: boolean;
  oldestDetachedWaitSteps?: number; oldestBodyImpactWaitSteps?: number;
  completedPlanAgeSteps?: number;
  implicitLostCellsTotal?: number; implicitLostMassKg?: number;
  implicitLosses?: ImplicitLoss[];
  editsOffered?: number; editsAccepted?: number; editsWaiting?: number; editsInProgress?: number; oldestEditWaitSteps?: number;
  workByKind?: Record<string, { units: number; ms: number }>;
  looseCells?: number; looseMassKg?: number; oldestPacketWaitSteps?: number;
  materialBalance?: unknown;
  unclassifiedWorkUnits?: number;
  [field: string]: unknown;
};
interface Fixture {
  id: string;
  route: string;
  steps: number;
  edits: Edit[];
  city?: CityCaseId;
}
interface CutTrace {
  initiallyOccupied: boolean;
  firstRemovedAt: number | null;
}

const fixtures: Fixture[] = Object.keys(cityCases).map(key => {
  const city = key as CityCaseId;
  return { id: city, city, route: `engineV2=stadtblock&stadtfall=${city}&stadtschritt=hand`,
    steps: cityCases[city].steps, edits: cityScheduledEdits(city) };
});
const hall = "engineV2=einsturz&bauwerk=halle";
const roofCuts: { step: number; kind: "cut"; cell: Cell }[] = Array.from({ length: 600 }, (_, i) =>
  ({ step: 1 + i, kind: "cut", cell: [24 + 4 * (i % 28), 34 + 4 * (Math.floor(i / 28) % 2), 8 + 8 * Math.floor(i / 56)] }));
const separationOfferStep = 112;
const separationCut = roofCuts[separationOfferStep - 1];
const cutControlId = "hall-roof-cuts-control";
fixtures.push(
  { id: "hall-spheres", route: hall, steps: 1800, edits: Array.from({ length: 120 }, (_, i) =>
    ({ step: 1 + 10 * i, kind: "sphere", cell: [28 + 9 * (i % 12), 37, 12 + 10 * Math.floor(i / 12)], radius: 5, impulse: 2 })) },
  { id: "hall-roof-cuts", route: hall, steps: 600, edits: roofCuts },
  { id: "hall-roof", route: hall, steps: 240, edits: [{ step: 1, kind: "structure-blast" }] },
  { id: "sphere-burst", route: hall, steps: 600, edits: Array.from({ length: 20 }, (_, i) =>
    ({ step: 1, kind: "sphere", cell: [28 + 9 * (i % 12), 37, 12 + 10 * Math.floor(i / 12)], radius: 16, impulse: 2 })) },
  { id: "haufen800", route: "engineV2=haufen&count=800", steps: 3600, edits: [] },
);

const out = process.env.HESTIA_LIMITS_OUT;
const preview = process.env.HESTIA_LIMITS_PREVIEW_DIR ?? fileURLToPath(new URL("../../dist", import.meta.url));
const profile = process.env.HESTIA_LIMITS_PROFILE ?? "candidate";
const schutt1b = profile === "schutt-1b" || profile === "schutt-1b-schnittkontrolle";
const schuttCutControl = profile === "schutt-schnittkontrolle" || profile === "schutt-1b-schnittkontrolle";
const schutt = schutt1b || profile === "schutt" || schuttCutControl;
const priorSchuttDirs = schutt && !schuttCutControl ? (process.env.HESTIA_SCHUTT_PRIOR_OUT ?? "").split(delimiter).filter(Boolean) : [];
const schuttStepLimit = schuttCutControl ? 660 : Number(process.env.HESTIA_SCHUTT_STEP_LIMIT ?? 7200);
if (schutt && (!Number.isSafeInteger(schuttStepLimit) || schuttStepLimit < (schuttCutControl ? 660 : 1830))) {
  throw new Error("HESTIA_SCHUTT_STEP_LIMIT must include the last fixed comparison and its 30-step quiet window");
}
const hallProfile = ["halle-ui", "halle-sequenzen", "halle-endstand"].includes(profile);
if (!hallProfile && !schutt && !["base", "candidate", "nacharbeit", "pilot", "arbeit", "geraet", "uhrprobe"].includes(profile)) {
  throw new Error("Bad HESTIA_LIMITS_PROFILE");
}
const pilot = profile === "pilot";
const followup = profile === "nacharbeit" || pilot;
const workProbe = profile === "arbeit";
const clockProbe = profile === "uhrprobe";
const returnColliderFullUnits = followup || schutt ? Number(process.env.HESTIA_LIMITS_RETURN_COLLIDER_UNITS) : 650;
if (!Number.isSafeInteger(returnColliderFullUnits) || returnColliderFullUnits <= 0) {
  throw new Error("Set HESTIA_LIMITS_RETURN_COLLIDER_UNITS to this build's nominal full return-collider price");
}
if (followup || schuttCutControl) fixtures.push({ id: cutControlId, route: hall, steps: 600, edits: roofCuts.slice(0, separationOfferStep) });
const workKinds = ["edit", "stability", "connectivity", "searchSetup", "bodyPlanning", "bodyFormation",
  "release", "colliderBuild", "retirement", "impactFracture"];
if (schutt) workKinds.push("loose");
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

async function priorSchuttRun(fixture: string, name: string) {
  for (const root of priorSchuttDirs) {
    const folder = join(root, fixture);
    const text = await readFile(join(folder, `${name}.json`), "utf8").catch(error => {
      if (error.code !== "ENOENT") throw error;
      return null;
    });
    if (text !== null) {
      await access(join(folder, `${name}.steps.json.gz`));
      return text;
    }
  }
  return null;
}

const stopSchuttCheckpoints = new WeakMap<Page, () => Promise<void>>();
if (schutt) {
  test.afterEach(async ({ page }, testInfo) => {
    await stopSchuttCheckpoints.get(page)?.();
    if (!out || testInfo.status === testInfo.expectedStatus) return;
    const id = fixtures.find(fixture => testInfo.title === `${fixture.id} simd-6t`)?.id;
    if (!id) return;
    const folder = join(out, id);
    const name = `simd-6t-${testInfo.repeatEachIndex + 1}`;
    for (const suffix of [".steps.json.gz", ".partial.steps.json.gz"]) {
      if (await access(join(folder, name + suffix)).then(() => true, () => false)) return;
    }
    await mkdir(folder, { recursive: true });
    const header = await page.evaluate(() => {
      const state = window.__engineV2;
      return state ? { count: state.steps.length, url: location.href, frames: state.frames, fatal: state.fatal }
        : { count: 0, url: location.href, noProbe: true };
    }).catch(error => ({ captureError: String(error) }));
    const partial = { ...header, ...await collectSchuttSteps(page, "count" in header ? header.count ?? 0 : 0) };
    await writeFile(join(folder, `${name}.partial.steps.json.gz`), gzipSync(JSON.stringify(partial)), { flag: "wx" });
    await writeFile(join(folder, `${name}.partial.json`), JSON.stringify({
      fixture: id, profile, repeat: testInfo.repeatEachIndex + 1, status: testInfo.status,
      errors: testInfo.errors.map(error => error.message),
      observedSteps: partial.steps.length,
    }, null, 2) + "\n", { flag: "wx" });
  });
}

for (const fixture of fixtures) for (const threads of [0, 6] as const) for (const simd of [false, true]) {
  if (profile === "geraet" || hallProfile) continue;
  if (schutt && !(simd && threads === 6 && fixture.id !== "haufen800" &&
      schuttCutControl === (fixture.id === cutControlId))) continue;
  if (clockProbe && !(simd && threads === 0 && ["F4", "hall-spheres"].includes(fixture.id))) continue;
  if (profile === "base" && !(threads === 6 && simd && ["F4", "hall-spheres", "hall-roof"].includes(fixture.id))) continue;
  if (workProbe && !(threads === 6 && simd && fixture.id !== "haufen800")) continue;
  if (pilot && !(threads === 6 && simd && fixture.id !== "haufen800")) continue;
  if (followup && threads === 6 && !simd) continue;
  if (fixture.id === cutControlId && !(threads === 6 && simd)) continue;
  const lane = `${simd ? "simd" : "scalar"}-${threads}t`;
  const liveClock = schutt || clockProbe || (profile === "nacharbeit" && (threads === 0 || fixture.id === "haufen800"));
  const followupGate = followup && !liveClock && fixture.id !== cutControlId && simd && threads === 6;
  const traceCut = (followup || schutt) && simd && threads === 6 && [cutControlId, "hall-roof-cuts"].includes(fixture.id);
  test(`${fixture.id} ${lane}`, async ({ page, browser }, testInfo) => {
    const schuttQuietTimeout = Math.max(180_000, 10_000 + Math.ceil(schuttStepLimit / 60 * 1500));
    if (schutt && schuttStepLimit > 7200) test.setTimeout(schuttQuietTimeout + 150_000);
    if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
    const folder = join(out, fixture.id);
    const name = `${lane}-${testInfo.repeatEachIndex + 1}`;
    const variant = `${threads ? "threaded-" : ""}${simd ? "simd" : "scalar"}`;
    const wasm = await readFile(join(preview, "engine-v2", variant, "hestia_core_bg.wasm"));
    const expectedWasmSha256 = createHash("sha256").update(wasm).digest("hex");
    const previousSchutt = await priorSchuttRun(fixture.id, name);
    if (previousSchutt) {
      expect(JSON.parse(previousSchutt)).toMatchObject({ profile, fixture: fixture.id, lane, repeat: testInfo.repeatEachIndex + 1,
        expectedWasmSha256, endReplay: { wasmSha256: expectedWasmSha256 } });
      test.skip(true, "Verified original report and step evidence for the same WASM build");
    }
    await mkdir(folder, { recursive: true });
    const begin = new Date().toISOString();
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(String(error)));
    const diagnostics = schutt && process.env.HESTIA_SCHUTT_CHECKPOINTS === "1";
    if (diagnostics) stopSchuttCheckpoints.set(page, collectSchuttCheckpoints(page, folder, name));
    const schuttPictures = schutt && testInfo.repeatEachIndex === 0 && ["F4", "hall-spheres"].includes(fixture.id);
    const restDeadline = schutt1b ? ({ F4: 1800, "hall-roof-cuts": 1800, "hall-spheres": 2400 } as Record<string, number>)[fixture.id] : undefined;
    const requiredQuietFields = restDeadline ? [...quietFields, "bodyCount"] : quietFields;
    await page.addInitScript(({ city, edits, steps, liveClock, observed, size, bytes, schuttPictures, fixedInputs }) => {
      if (schuttPictures) {
        const captures: { name: string; step: number; frame: number; png?: string; error?: string }[] = [];
        Reflect.set(window, "__schuttPictures", captures);
        const raf = window.requestAnimationFrame.bind(window);
        window.requestAnimationFrame = callback => raf(time => {
          const previous = window.__engineV2?.frames.at(-1)?.frame;
          callback(time);
          const view = window.__engineV2;
          const latest = view?.frames.at(-1);
          if (!latest || latest.frame === previous || captures.length === 3) return;
          const inputStep = edits[0].step;
          const endPicture = Reflect.get(window, "__schuttEndPicture") as { step: number; name: string } | undefined;
          const name = endPicture && latest.step >= endPicture.step ? endPicture.name
            : latest.step < inputStep ? "vorher"
            : latest.step >= inputStep + 30 && view?.steps[latest.step - 1]?.report.movingBodies ? "mitten" : undefined;
          if (!name || captures.some(capture => capture.name === name)) return;
          const capture: typeof captures[number] = { name, step: latest.step, frame: latest.frame };
          captures.push(capture);
          const layers = document.querySelectorAll<HTMLCanvasElement>(".sprengplatz canvas");
          if (!layers.length || layers.length > 2) { capture.error = `Unexpected product canvas count ${layers.length}`; return; }
          const [gpu, particles] = Array.from(layers);
          const composed = new OffscreenCanvas(gpu.width, gpu.height);
          const ctx = composed.getContext("2d");
          if (!ctx) { capture.error = "Cannot compose product canvases"; return; }
          try {
            ctx.drawImage(gpu, 0, 0);
            if (particles?.width && particles.height) ctx.drawImage(particles, 0, 0, gpu.width, gpu.height);
            void composed.convertToBlob().then(blob => {
              const reader = new FileReader();
              reader.onload = () => { capture.png = String(reader.result).split(",")[1]; };
              reader.onerror = () => { capture.error = String(reader.error); };
              reader.readAsDataURL(blob);
            }).catch(error => { capture.error = String(error); });
          } catch (error) {
            capture.error = String(error);
          }
        });
      }
      // Only the test controls delivery of the fixed input schedule and the simulation clock.
      const post = Worker.prototype.postMessage;
      let scheduledWorker: Worker | undefined;
      const liveInputs: { step: number; edit: unknown }[] = [];
      if (fixedInputs) Reflect.set(window, "__limitsLiveInputs", liveInputs);
      Worker.prototype.postMessage = function (message, ...options: unknown[]) {
        if (fixedInputs && this === scheduledWorker && message?.type === "edit") {
          liveInputs.push({ step: window.__engineV2?.steps.at(-1)?.report.step ?? 0, edit: message });
          return;
        }
        if (message?.type === "start" && message.measure && "wasmUrl" in message) {
          scheduledWorker = this;
          if (!city) message = { ...message, scheduledEdits: edits, stateHashStep: steps, manualSteps: !liveClock };
          Reflect.set(window, "__limitsStep", () => post.call(this, { type: "advance-step" }));
          Reflect.set(window, "__limitsCapture", () => post.call(this, { type: "capture-replay" }));
          if (observed) {
            const trace: CutTrace = { initiallyOccupied: false, firstRemovedAt: null };
            const block = observed.map(value => Math.floor(value / size));
            const [x, y, z] = observed.map((value, index) => value - size * block[index]);
            const bit = x + size * (y + size * z);
            Reflect.set(window, "__limitsCutTrace", trace);
            this.addEventListener("message", ({ data }: MessageEvent<WorkerUpdate>) => {
              if (data.type !== "ready" && data.type !== "step") return;
              // Read the fixed cut's centre bit from the product worker's published terrain deltas.
              const { blockKeys, blockBits } = data.changes;
              for (let index = 0; index < blockKeys.length; index += 3) {
                if (!block.every((value, axis) => value === blockKeys[index + axis])) continue;
                const occupied = (blockBits[index / 3 * bytes + (bit >> 3)] & (1 << (bit & 7))) !== 0;
                if (data.type === "ready") trace.initiallyOccupied = occupied;
                else if (trace.initiallyOccupied && !occupied) trace.firstRemovedAt ??= data.report.step;
                break;
              }
            });
          }
        }
        return Reflect.apply(post, this, [message, ...options]);
      };
    }, { city: fixture.city, edits: fixture.edits, steps: fixture.steps, liveClock, schuttPictures, fixedInputs: schutt1b,
      observed: traceCut ? separationCut.cell : undefined, size: blockSize, bytes: blockBytes });
    const route = liveClock ? fixture.route.replace("&stadtschritt=hand", "") : fixture.route;
    await page.goto(`/?${route}&measure=1&simd=${Number(simd)}&kernThreads=${threads}`);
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
    let liveCityStop: { quietCheckpoint: number; reachedQuiet: boolean; requestSentAfter: number } | undefined;
    let schuttStop: { step: number; quiet: boolean; limit: number } | undefined;
    const pictureSteps: number[] = [];
    async function picture(step: number) {
      if (testInfo.repeatEachIndex !== 0 || !simd || threads !== 6) return;
      await page.waitForFunction(step => window.__engineV2!.frames.some(frame => frame.step === step && frame.gpu),
        step, { timeout: 20_000 });
      await writeFile(join(folder, `${name}-step-${step}.png`), await page.screenshot(), { flag: "wx" });
      pictureSteps.push(step);
    }

    async function advanceTo(step: number) {
      while (target < step) {
        const count = Math.min(30, step - target);
        target += count;
        await advance(page, count, target);
      }
    }
    if (liveClock) {
      target = fixture.steps;
      await page.waitForFunction(step => {
        const probe = window.__engineV2!;
        return probe.fatal || (probe.steps.at(-1)?.report.step ?? 0) >= step;
      }, target, { timeout: 180_000 });
      if (schutt) {
        const limit = schuttStepLimit;
        const checkpoint = await page.waitForFunction(({ start, limit, quietFields }) => {
          const probe = window.__engineV2!;
          if (probe.fatal) throw new Error(probe.fatal);
          const step = Math.min(probe.steps.length, limit);
          // A sustained quiet window rejects a transiently empty queue.
          if (step >= start + 29 && probe.steps.slice(step - 30, step).every(({ report }) =>
            report.looseHistoryPending !== true &&
            quietFields.every(field => (report as unknown as Record<string, unknown>)[field] === 0))) {
            return { step, quiet: true, limit };
          }
          return step === limit && { step, quiet: false, limit };
        }, { start: fixture.id === "F4" ? 901 : fixture.steps, limit, quietFields: requiredQuietFields }, { timeout: schuttQuietTimeout, polling: 100 })
          .then(handle => handle.jsonValue(), async error => {
            const step = await page.evaluate(() => {
              if (window.__engineV2?.fatal) throw new Error(window.__engineV2.fatal);
              return window.__engineV2?.steps.at(-1)?.report.step;
            });
            if (!step || !String(error).includes("Timeout")) throw error;
            return { step, quiet: false, limit };
          });
        if (!checkpoint) throw new Error("Missing Schutt quiet checkpoint");
        schuttStop = checkpoint;
        if (schuttPictures) {
          const name = checkpoint.quiet ? "ruhe" : "messende";
          await page.evaluate(end => Reflect.set(window, "__schuttEndPicture", end), { step: checkpoint.step, name });
          await page.waitForFunction(expected => {
            const pictures = Reflect.get(window, "__schuttPictures") as { name: string; png?: string; error?: string }[];
            return pictures.some(picture => picture.name === expected && (picture.png || picture.error));
          }, name, { timeout: 5000 }).catch(() => undefined);
        }
        const requestedAfter = await page.evaluate(() => {
          const step = window.__engineV2!.steps.at(-1)!.report.step;
          (Reflect.get(window, "__limitsCapture") as () => void)();
          return step;
        });
        const hash = await page.waitForFunction(after => window.__engineV2!.steps.find(({ report }) =>
          report.step > after && report.stateHash)?.report.step ?? false,
        requestedAfter, { timeout: 20_000 });
        target = Number(await hash.jsonValue());
      } else if (fixture.city === "F4") {
        const checkpoint = await page.waitForFunction(({ fixed, limit }) => {
          const probe = window.__engineV2!;
          if (probe.fatal) throw new Error(probe.fatal);
          for (let step = fixed; step <= Math.min(limit, probe.steps.length); step += 30) {
            const row = probe.steps[step - 1].report;
            if (row.activeBodies === 0 && row.releaseQueueLength === 0) return { step, quiet: true };
          }
          return probe.steps.length >= limit ? { step: limit, quiet: false } : false;
        }, { fixed: fixture.steps, limit: cityCases.F4.limitSteps }, { timeout: 180_000, polling: 50 });
        const stopped = await checkpoint.jsonValue();
        if (!stopped) throw new Error("Missing F4 quiet checkpoint");
        const requestSentAfter = await page.evaluate(() => {
          const step = window.__engineV2!.steps.at(-1)!.report.step;
          (Reflect.get(window, "__limitsCapture") as () => void)();
          return step;
        });
        const hashed = await page.waitForFunction(after => {
          const probe = window.__engineV2!;
          if (probe.fatal) throw new Error(probe.fatal);
          return probe.steps.find(({ report }) => report.step > after && report.stateHash)?.report.step ?? false;
        }, requestSentAfter, { timeout: 20_000 });
        const hashedStep = await hashed.jsonValue();
        if (typeof hashedStep !== "number") throw new Error("Missing F4 live end hash");
        target = hashedStep;
        liveCityStop = { quietCheckpoint: stopped.step, reachedQuiet: stopped.quiet, requestSentAfter };
      }
    } else {
      const initialPictureStep = fixture.edits[0]?.step ? fixture.edits[0].step - 1 : 0;
      await advanceTo(initialPictureStep);
      await picture(initialPictureStep);
      const damagePictureStep = (fixture.edits[0]?.step ?? 1) + 119;
      await advanceTo(damagePictureStep);
      await picture(damagePictureStep);
      await advanceTo(fixture.steps);
    }
    if (fixture.city === "F4" && !liveClock) {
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
    await page.waitForFunction(({ target, liveClock }) => {
      const probe = window.__engineV2!;
      return probe.fatal || probe.frames.some(frame => frame.gpu && (liveClock ? frame.step > 0 && frame.step <= target :
        frame.step === target));
    }, { target, liveClock }, { timeout: 20_000 });
    const finishedAt = new Date().toISOString();
    const data = await page.evaluate(({ target, liveClock, schutt }) => {
      const { steps, frames, fatal, timeScale } = window.__engineV2!;
      const captured = schutt ? [] : steps.slice(0, target);
      return { steps: captured, fatal, cutTrace: Reflect.get(window, "__limitsCutTrace") as CutTrace | undefined,
        frames: frames.filter(frame => frame.step <= target).map(({ frame, step, gpu, completedAt, submittedAt, cpuIntervalMs }) =>
        ({ frame, step, frameMs: gpu?.frameMs ?? null, gpu, completedAt, submittedAt, cpuIntervalMs })),
        timeScale: liveClock ? timeScale.filter(sample => sample.startAt + 1000 <= (steps[target - 1]?.endedAt ?? 0)) : undefined };
    }, { target, liveClock, schutt });
    if (schutt) {
      const readback = await collectSchuttSteps(page, target);
      data.steps = readback.steps;
      if (readback.captureError) {
        await writeFile(join(folder, `${name}.partial.steps.json.gz`),
          gzipSync(JSON.stringify({ ...data, captureError: readback.captureError })), { flag: "wx" });
        await writeFile(join(folder, `${name}.partial.json`), JSON.stringify({
          fixture: fixture.id, profile, repeat: testInfo.repeatEachIndex + 1,
          observedSteps: data.steps.length, expectedSteps: target, error: readback.captureError,
        }, null, 2) + "\n", { flag: "wx" });
        throw new Error(readback.captureError);
      }
    }
    expect(data.fatal).toBeUndefined();
    if (!liveClock) await picture(target);
    const rows = data.steps.map(({ report }) => report as CoreReport);
    const last = rows.at(-1)!;
    const fixed = rows[fixture.steps - 1];
    const liveCheckpoints = liveClock ? [...new Set([fixture.edits[0]?.step ? fixture.edits[0].step - 1 : 0,
      (fixture.edits[0]?.step ?? 1) + 119, fixture.steps, target])].map(step => {
      const observed = data.frames.filter(frame => frame.gpu).find(frame => frame.step >= step);
      return { requestedStep: step, gpuFrame: observed?.frame ?? null, observedStep: observed?.step ?? null,
        exact: observed?.step === step };
    }) : undefined;
    const liveF4Extension = liveCityStop && {
      ...liveCityStop, fixedStep: fixture.steps, capturedHashStep: target,
      furtherSteps: target - fixture.steps,
      additionalWallMs: data.steps.at(-1)!.endedAt - data.steps[fixture.steps - 1].endedAt,
    };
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
      const cells = row.initialCells - row.terrainCells - (schutt ? row.looseCells! : 0) - row.bodyCells - row.particleCells
        - row.directRemovedCellsTotal - row.unspawnedCells - implicitCells;
      const massKg = row.initialMassKg - row.terrainMassKg - (schutt ? row.looseMassKg! : 0) - row.bodyMassKg - row.particleMassKg
        - row.directRemovedMassKg - row.unspawnedMassKg - implicitMassKg;
      return { step: row.step, cells, massKg, eventCells: implicitCells - eventCells, eventMassKg: implicitMassKg - eventMassKg };
    });
    const violations = balance.filter(row => row.cells !== 0 || row.eventCells !== 0 ||
      [row.massKg, row.eventMassKg].some(kg => !Number.isFinite(kg) || Math.abs(kg) > 0.000001));
    const lossProtocolErrors = rows.filter(row => profile !== "base" && (
      !Number.isSafeInteger(row.implicitLostCellsTotal) || !Number.isFinite(row.implicitLostMassKg)
      || !Array.isArray(row.implicitLosses) || row.implicitLosses.some(event =>
        !(schutt1b ? ["outsideWorldSide", "belowFloor"].includes(event.reason) :
          schutt ? event.reason === "belowFloor" : ["returnRemnant", "belowFloor"].includes(event.reason)) || !Number.isSafeInteger(event.bodyId)
        || !Array.isArray(event.positionM) || event.positionM.length !== 3 || !event.positionM.every(Number.isFinite)
        || !Number.isSafeInteger(event.materialId) || !Number.isSafeInteger(event.cellCount)
        || event.cellCount <= 0 || !Number.isFinite(event.massKg) || event.massKg <= 0))).map(row => row.step);
    const colliderUnitViolations = rows.filter(row => profile !== "base" && (
      ![row.returnColliderWorkUnits, row.returnColliderOperations, row.returnColliderFullOperations,
        row.returnWorkUnits].every(value => Number.isSafeInteger(value) && value >= 0)
      || row.returnColliderFullOperations > row.returnColliderOperations
      || returnColliderFullUnits * row.returnColliderFullOperations > row.returnColliderWorkUnits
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
    const theoreticalTimeFactor = worst ? Math.min(1, 1000 / worst.totalCoreMs) : null;
    const liveTimeScale = data.timeScale?.length ? {
      samples: data.timeScale.length,
      minimum: Math.min(...data.timeScale.map(sample => sample.factor)),
      average: data.timeScale.reduce((total, sample) => total + sample.factor, 0) / data.timeScale.length,
      minimumStepsPerSecond: Math.min(...data.timeScale.map(sample => sample.steps)),
      belowSixtySeconds: data.timeScale.filter(sample => sample.steps < 60).length,
      elapsedFirstToLastMs: data.steps.at(-1)!.endedAt - data.steps[0].startedAt,
    } : undefined;
    const inputStep = fixture.edits[0]?.step ?? 0;
    const firstMovement = rows.find(row => row.step >= inputStep && row.movingBodies > 0)?.step ?? null;
    const effectSteps = inputStep ? {
      input: inputStep,
      firstRemoval: rows.find(row => row.step >= inputStep && row.removedCells > 0)?.step ?? null,
      firstRelease: rows.find(row => row.step >= inputStep && row.releasedBodies > 0)?.step ?? null,
      firstBurstDrain: fixture.id === "sphere-burst" ? rows.find(row => row.step >= inputStep &&
        row.editsWaiting === 0 && row.editsInProgress === 0)?.step ?? null : null,
    } : undefined;
    const firstPostReleasePhysics = effectSteps?.firstRelease == null ? undefined : rows.find(row =>
      row.step >= effectSteps.firstRelease! && row.physicsSubsteps > 0);
    const physicsAfterRelease = firstPostReleasePhysics && {
      releasedAt: effectSteps!.firstRelease, physicsAt: firstPostReleasePhysics.step,
      physicsMs: firstPostReleasePhysics.physicsMs, physicsStepMs: firstPostReleasePhysics.physicsStepMs,
      totalMs: firstPostReleasePhysics.totalMs,
    };
    const detachedTelemetryErrors = followup || schutt ? rows.filter(row =>
      ![row.detachedWaitingCells, row.detachedWaitingParts, row.oldestDetachedWaitSteps, row.oldestBodyImpactWaitSteps, row.completedPlanAgeSteps,
        row.oldestPlanWaitSteps, row.releaseWaitMaxSteps]
        .every(value => value !== undefined && Number.isSafeInteger(value) && value >= 0)
      || typeof row.detachedWaitingCountsExact !== "boolean"
      || (row.detachedWaitingCountsExact === true && (row.detachedWaitingParts ?? 0) > (row.detachedWaitingCells ?? 0))
      || (row.detachedWaitingCells ?? 0) > row.terrainCells).map(row => row.step) : [];
    const waitHistory = followup || schutt ? {
      errors: detachedTelemetryErrors,
      peakDetachedCells: Math.max(...rows.map(row => row.detachedWaitingCells ?? 0)),
      endDetachedCells: last.detachedWaitingCells,
      peakDetachedParts: Math.max(...rows.map(row => row.detachedWaitingCountsExact ? row.detachedWaitingParts ?? 0 : 0)),
      peakDetachedPartsUpperBound: Math.max(...rows.map(row => row.detachedWaitingCountsExact === false ? row.detachedWaitingParts ?? 0 : 0)),
      endDetachedParts: last.detachedWaitingParts,
      countInexactSteps: rows.filter(row => row.detachedWaitingCountsExact === false).length,
      endCountsExact: last.detachedWaitingCountsExact,
      maxDetachedAge: Math.max(...rows.map(row => row.oldestDetachedWaitSteps ?? 0)),
      maxPublishedAge: last.releaseWaitMaxSteps,
      maxPlanAge: Math.max(...rows.map(row => Math.max(row.oldestPlanWaitSteps, row.completedPlanAgeSteps ?? 0))),
      maxCompletedPlanAge: Math.max(...rows.map(row => row.completedPlanAgeSteps ?? 0)),
      maxBodyImpactAge: Math.max(...rows.map(row => row.oldestBodyImpactWaitSteps ?? 0)),
      endDetachedAge: last.oldestDetachedWaitSteps,
      endPlanAge: last.oldestPlanWaitSteps,
      endBodyImpactAge: last.oldestBodyImpactWaitSteps,
    } : undefined;
    const workKindErrors = (workProbe || schutt || (followup && !liveClock)) ? rows.filter(row =>
      workKinds.some(kind => {
        const sample = row.workByKind?.[kind];
        return !sample || !Number.isSafeInteger(sample.units) || sample.units < 0 ||
          !Number.isFinite(sample.ms) || sample.ms < 0;
      }) || row.unclassifiedWorkUnits === undefined || !Number.isSafeInteger(row.unclassifiedWorkUnits) ||
      row.unclassifiedWorkUnits < 0 ||
      workKinds.reduce((total, kind) => total + (row.workByKind?.[kind]?.units ?? 0), row.unclassifiedWorkUnits) !== row.workUnits
    ).map(row => row.step) : [];
    const maxResidualMs = Math.max(...rows.map(row => row.totalMs - row.physicsMs));
    const longSteps = rows.filter(row => row.totalMs > 16.7).map(row => ({
      step: row.step, totalMs: row.totalMs, exclusivePhases: row.phaseTimings,
      phases: Object.fromEntries(Object.keys(phaseSamples).map(key => [key, row[key]])),
    }));
    const firstTerrainRelease = traceCut ? rows.find((row, i) => schutt
      ? row.step >= (data.cutTrace?.firstRemovedAt ?? Infinity) &&
        row.releasedBodies > 0 && row.fragmentCellsTotal > (rows[i - 1]?.fragmentCellsTotal ?? 0)
      : row.fragmentCellsTotal > 0) : undefined;
    const separation = traceCut && {
      cut: separationCut.cell,
      offeredAt: separationOfferStep,
      initiallyOccupied: data.cutTrace?.initiallyOccupied ?? false,
      committedAt: data.cutTrace?.firstRemovedAt ?? null,
      firstTerrainRelease: firstTerrainRelease?.step ?? null,
      firstReleasedCells: schutt && firstTerrainRelease ? firstTerrainRelease.fragmentCellsTotal -
        (rows[firstTerrainRelease.step - 2]?.fragmentCellsTotal ?? 0) : firstTerrainRelease?.fragmentCellsTotal ?? 0,
    };
    const separationObservable = Boolean(separation && separation.initiallyOccupied && separation.committedAt !== null &&
      separation.committedAt >= separation.offeredAt && separation.firstTerrainRelease !== null &&
      separation.firstTerrainRelease >= separation.committedAt);
    const gateMeasures = followupGate && waitHistory ? {
      g1: longSteps.length === 0,
      g2: maxResidualMs <= 8,
      g3: worstAverageMs !== null && worstAverageMs <= 8,
      b: separation ? separationObservable && separation.firstTerrainRelease! - separation.offeredAt <= 120 : null,
      c: detachedTelemetryErrors.length === 0 &&
        Math.max(waitHistory.maxDetachedAge, waitHistory.maxPublishedAge, waitHistory.maxPlanAge, waitHistory.maxBodyImpactAge) <= 300 &&
        (fixture.id !== "hall-spheres" || (last.detachedWaitingCountsExact === true && (last.detachedWaitingParts ?? Infinity) <= 200)),
      d: ["F4", "hall-roof"].includes(fixture.id) ? firstMovement !== null &&
        firstMovement <= (fixture.id === "F4" ? 64 : 30) : null,
      e: effectSteps?.firstRelease != null ? Boolean(physicsAfterRelease && physicsAfterRelease.physicsMs <= 8) : null,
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
    const editAdmission = profile !== "base" ? {
      offered, accepted, admissionErrors,
      external: data.steps.reduce((total, sample) => total + sample.edits.length, 0),
      firstStepOffered: rows[0].editsOffered,
      peakWaiting: Math.max(...rows.map(row => row.editsWaiting ?? 0)),
      endWaiting: last.editsWaiting,
      endInProgress: last.editsInProgress,
      oldestWaitSteps: Math.max(...rows.map(row => row.oldestEditWaitSteps ?? 0)),
    } : undefined;
    const schuttEvidence = schutt && schuttStop && waitHistory ? {
      latestComparableStep: fixture.id === "F4" ? 901 : fixture.steps,
      quiet: schuttStop,
      readback: { stepChunk: 120, checkpointsDuringRun: diagnostics },
      endQuiet: isSchuttQuiet(last) && (!restDeadline || last.bodyCount === 0),
      finalRestStart: schuttStop.quiet ? rows.reduce((first, row) =>
        isSchuttQuiet(row) && (!restDeadline || row.bodyCount === 0) ? first : row.step + 1, 1) : null,
      progressAudit: schutt1b ? auditProgress(rows) : null,
      lossesByReason: schutt1b ? rows.reduce((counts, row) => {
        for (const loss of row.implicitLosses ?? []) {
          const bucket = counts[loss.reason];
          if (bucket) { bucket.events++; bucket.cells += loss.cellCount; }
        }
        return counts;
      }, { outsideWorldSide: { events: 0, cells: 0 }, belowFloor: { events: 0, cells: 0 } }) : undefined,
      timing: timingSummary(rows, data.frames.filter(frame => frame.step > 0)),
      materialErrors: rows.flatMap((row, i) => {
        const errors = auditMaterials(row, rows[0].materialBalance, rows[i - 1]?.materialBalance);
        return errors.length ? [{ step: row.step, errors }] : [];
      }),
      stepErrors: rows.flatMap(row => {
        const errors = auditSchuttStep(row, !schutt1b);
        return errors.length ? [{ step: row.step, errors }] : [];
      }),
      progress: rows.filter((row, i) => row.step === fixture.steps || row.step % 600 === 0 || i === rows.length - 1)
        .map(row => ({
          step: row.step, looseCells: row.looseCells, particleCells: row.particleCells,
          flightPackets: row.flightPackets, looseActiveCells: row.looseActiveCells,
          depositedCellsTotal: row.depositedCellsTotal, oldestPacketWaitSteps: row.oldestPacketWaitSteps,
          looseWorkUnits: row.looseWorkUnits, activeBodies: row.activeBodies, releaseQueueLength: row.releaseQueueLength,
        })),
      maxWaitSteps: Math.max(waitHistory.maxDetachedAge, waitHistory.maxPublishedAge, waitHistory.maxPlanAge,
        waitHistory.maxBodyImpactAge, ...rows.map(row => Math.max(row.oldestPacketWaitSteps ?? Infinity,
          schutt1b ? (row.completedPacketAgeSteps ?? Infinity) : 0))),
      picturesRequired: schuttPictures,
      material: {
        vergleich: stockSummary(rows[(fixture.id === "F4" ? 901 : fixture.steps) - 1]),
        ruhe: stockSummary(last),
      },
    } : undefined;
    const capturedPictures = schuttPictures ? await page.evaluate(() => {
      const captures = Reflect.get(window, "__schuttPictures") as { name: string; step: number; frame: number; png?: string; error?: string }[];
      return captures.map(picture => {
        const frame = window.__engineV2!.frames.find(frame => frame.frame === picture.frame);
        return { ...picture, completedAt: frame?.completedAt, gpu: frame?.gpu };
      });
    }) : [];
    const schuttImages: (Omit<typeof capturedPictures[number], "png"> & { file?: string })[] = [];
    for (const { png, ...picture } of capturedPictures) {
      const file = png && `${name}-${picture.name}-step-${picture.step}.png`;
      if (file && png) await writeFile(join(folder, file), Buffer.from(png, "base64"), { flag: "wx" });
      schuttImages.push({ ...picture, file });
    }
    const atMost = (value: number | null, limit: number) => value !== null && value <= limit;
    const schuttGates = schuttEvidence && {
      a: violations.length === 0 && lossProtocolErrors.length === 0 && schuttEvidence.materialErrors.length === 0,
      quiet: schuttEvidence.quiet.quiet && schuttEvidence.endQuiet,
      restDeadline: !restDeadline || schuttEvidence.finalRestStart !== null && schuttEvidence.finalRestStart <= restDeadline,
      phaseResidual: schutt1b ? (schuttEvidence.progressAudit?.residualP999Ms ?? Infinity) < 1 : null,
      discardedWork: schutt1b ? (schuttEvidence.progressAudit?.discardedShare ?? Infinity) <= .1 : null,
      sleepAge: schutt1b ? (schuttEvidence.progressAudit?.sleepAge ?? Infinity) <= 300 : null,
      floor: schutt1b ? rows.every(row => row.implicitLosses?.every(loss => loss.reason === "outsideWorldSide"))
        && (fixture.id !== "F4" || last.implicitLostCellsTotal === 0) : null,
      stepContract: schuttEvidence.stepErrors.length === 0 && unitViolations.length === 0 &&
        colliderUnitViolations.length === 0 && workKindErrors.length === 0,
      overall: atMost(schuttEvidence.timing.totalMaxMs, 16.7),
      ownP999: atMost(schuttEvidence.timing.ownP999Ms, 8),
      ownMax: atMost(schuttEvidence.timing.ownMaxMs, 12),
      worstSecond: atMost(schuttEvidence.timing.worstSecondMeanMs, 8),
      frames: atMost(schuttEvidence.timing.frameP95Ms, 16.7),
      release: separation ? separationObservable && separation.firstTerrainRelease! - separation.committedAt! <= 120 : null,
      wait: detachedTelemetryErrors.length === 0 && schuttEvidence.maxWaitSteps <= 300,
      movement: ["F4", "hall-roof"].includes(fixture.id) ? firstMovement !== null &&
        firstMovement <= (fixture.id === "F4" ? 64 : 30) : null,
      pictures: schuttPictures ? (last.looseCells ?? 0) > 0 && ["vorher", "mitten", "ruhe"].every(name => schuttImages.some(
        picture => picture.name === name && picture.file && picture.gpu && picture.completedAt !== undefined)) : null,
    };
    const summary = {
      profile, fixture: fixture.id, lane, repeat: testInfo.repeatEachIndex + 1, begin, finishedAt,
      excludedLiveInputs: schutt1b ? await page.evaluate(() => Reflect.get(window, "__limitsLiveInputs")) : undefined,
      chrome: browser.version(), viewport: page.viewportSize(), route: page.url(), ...start,
      mode: liveClock ? "normal product-clock execution, rendered with the product WebGPU path" :
        "manual steps batched up to 30 through the product worker, rendered with the product WebGPU path",
      pictureSteps, expectedInputs: fixture.edits.length, editAdmission, expectedWasmSha256, returnColliderFullUnits,
      fixedReplay: fixed.replay, endReplay: last.replay,
      timing, timingError, phaseErrors, phaseMax, worstAverageMs,
      maxResidualMs, theoreticalTimeFactor, liveTimeScale, liveCheckpoints, liveF4Extension,
      schutt: schuttEvidence && { ...schuttEvidence, gates: schuttGates, images: schuttImages },
      gateMeasures, waitHistory, physicsAfterRelease,
      separation: separation || undefined, workKindErrors,
      checks: { worstAverageLe8: profile === "candidate" && simd && threads === 6 && ["F4", "hall-spheres", "hall-roof-cuts"].includes(fixture.id)
        ? worstAverageMs !== null && worstAverageMs <= 8 : null,
        cellAndMassBalance: violations.length === 0 && lossProtocolErrors.length === 0,
        workBudget: unitViolations.length === 0 && colliderUnitViolations.length === 0 },
      longSteps,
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
    expect(fixed.replay?.endStep).toBe(fixture.steps);
    if (fixture.id === "haufen800") {
      expect(last.replay?.haufenCount).toBe(800);
      expect(last.replay?.workLimits.activeLimit).toBe(800);
      expect(summary.spawnedHaufenBodies).toBe(800);
    }
    if (liveClock) {
      expect(liveTimeScale?.samples).toBeGreaterThan(0);
      expect(data.timeScale?.every(sample => Number.isSafeInteger(sample.steps) && sample.steps >= 0 &&
        sample.factor === sample.steps / 60)).toBe(true);
    }
    if (profile === "base") expect(last.replay?.wasmSha256).toBe(baseHashes[variant]);
    else {
      expect(last.replay?.wasmSha256).not.toBe(baseHashes[variant]);
      expect.soft(summary.checks.workBudget, "Arbeitsgrenze je Schritt").toBe(true);
      expect.soft(summary.checks.cellAndMassBalance, "Zell-, Massen- und Ereignisbilanz je Schritt").toBe(true);
      expect.soft(admissionErrors, "A1 Warteschlange je Schritt vollständig gebucht").toEqual([]);
      expect.soft(workKindErrors, "A Einheiten und Zeitfelder in jeder Arbeitsprobe").toEqual([]);
      expect.soft(detachedTelemetryErrors.length, "C fehlerhaft übertragene Bestands- und Altersschritte").toBe(0);
      if (fixture.id === cutControlId) {
        expect.soft(separationObservable, "B Kontrollpräfix belegt den Trennschnitt").toBe(true);
      }
      if (gateMeasures) for (const [gate, pass] of Object.entries(gateMeasures)) {
        if (pass !== null) expect.soft(pass, `Nacharbeit ${gate.toUpperCase()}`).toBe(true);
      }
      if (schuttGates) for (const [gate, pass] of Object.entries(schuttGates)) {
        if (pass !== null) expect.soft(pass, `Schutt ${gate}`).toBe(true);
      }
      if (summary.checks.worstAverageLe8 !== null) {
        expect.soft(summary.checks.worstAverageLe8, "G2 schlechteste Sekunde höchstens 8 ms je Schritt").toBe(true);
      }
      if (fixture.id === "sphere-burst") {
        expect.soft(editAdmission, "A1 alle 20 Eingaben ohne Verlust").toMatchObject({
          external: 20, firstStepOffered: 20, endWaiting: 0, endInProgress: 0,
        });
      }
      if (testInfo.repeatEachIndex > 0) {
        const previous: typeof summary = JSON.parse(await readFile(join(folder, `${lane}-1.json`), "utf8").catch(error => {
          if (!priorSchuttDirs.length || error.code !== "ENOENT") throw error;
          return priorSchuttRun(fixture.id, `${lane}-1`).then(text => {
            if (text === null) throw error;
            return text;
          });
        }));
        expect(fixed.replay).toEqual(previous.fixedReplay);
        // A live capture can arrive at a different later step even when the fixed state agrees.
        if ((!liveF4Extension && !schutt) || last.replay?.endStep === previous.endReplay?.endStep) {
          expect(last.replay).toEqual(previous.endReplay);
        }
      }
    }
  });
}

if (profile === "geraet") test("Gerätewahl im normalen S01-Produktlauf", async ({ page, browser }) => {
  if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
  await mkdir(out, { recursive: true });
  await page.goto("/?engineV2=stadtblock&measure=1&stadtfall=ruhe");
  await page.bringToFront();
  await page.waitForFunction(step => {
    const probe = window.__engineV2;
    return probe?.fatal || (probe?.steps.some(sample => sample.report.step === step) &&
      probe.frames.some(frame => frame.step > 0 && frame.gpu));
  }, cityRestSteps, { timeout: 120_000 });
  const result = await page.evaluate(step => {
    const probe = window.__engineV2;
    const report = probe?.steps.find(sample => sample.report.step === step)?.report as CoreReport | undefined;
    return {
      adapter: probe?.adapter, core: probe?.core, fatal: probe?.fatal, replay: report?.replay,
      visible: document.visibilityState === "visible", crossOriginIsolated: self.crossOriginIsolated,
      hardwareConcurrency: navigator.hardwareConcurrency,
      gpuFrames: probe?.frames.filter(frame => frame.step > 0 && frame.gpu).length,
    };
  }, cityRestSteps);
  expect(result.fatal).toBeUndefined();
  expectRx7900Xtx(result.adapter);
  expect(result).toMatchObject({ visible: true, crossOriginIsolated: true, core: { requested: null } });
  expect(result.core?.reason).not.toBe("address");
  expect(result.gpuFrames).toBeGreaterThan(0);
  expect(result.hardwareConcurrency).toBeGreaterThan(0);
  const wasmVariant = `${result.core?.threads ? "threaded-" : ""}${result.core?.simd ? "simd" : "scalar"}`;
  const wasm = await readFile(join(preview, "engine-v2", wasmVariant, "hestia_core_bg.wasm"));
  const expectedWasmSha256 = createHash("sha256").update(wasm).digest("hex");
  await writeFile(join(out, "geraet.json"), JSON.stringify({
    ...result, wasmVariant, expectedWasmSha256, chrome: browser.version(), route: page.url(),
  }, null, 2) + "\n", { flag: "wx" });
  await writeFile(join(out, "geraet.png"), await page.screenshot(), { flag: "wx" });
  expect(result.replay).toMatchObject({ endStep: cityRestSteps, wasmSha256: expectedWasmSha256,
    threads: result.core?.threads, simd: result.core?.simd });
});

const hallChecks = profile === "halle-ui" ? [
  { id: "sprengung", name: "Explosion über den Produktbutton", target: 3600, blast: true, marks: [], edits: [] },
  { id: "kontrolle", name: "Kontrolle ohne Eingriff", target: 300, blast: false, marks: [], edits: [] },
] : profile === "halle-sequenzen" || profile === "halle-endstand" ? [
  { id: "hall-spheres", name: "120 Kugeln", target: 1800, blast: false,
    marks: profile === "halle-endstand" ? [] : [310, 315, 700, 758, 762, 765, 768, 808],
    edits: fixtures.find(fixture => fixture.id === "hall-spheres")!.edits },
  ...(profile === "halle-sequenzen" ? [
    { id: "hall-roof-cuts", name: "600 Dachschnitte", target: 600, blast: false,
      marks: [440, 460, 463, 503, 509, 512, 518, 552, 555, 558], edits: roofCuts },
  ] : []),
] : [];
for (const scene of hallChecks) {
  test(`Halle · ${scene.name}`, async ({ page, browser }) => {
    if (!out) throw new Error("Set HESTIA_LIMITS_OUT to a new evidence directory");
    const folder = join(out, scene.id);
    const begin = new Date().toISOString();
    const plan = profile === "halle-endstand" ? JSON.parse(await readFile(join(out, "aufnahmeplan.json"), "utf8")) as
      { marks: number[]; stateHash: string; wasmSha256: string } : undefined;
    const marks = plan?.marks ?? scene.marks;
    if (plan) expect(plan.wasmSha256).toBe(process.env.HESTIA_LIMITS_EXPECTED_WASM_SHA256);
    await mkdir(folder, { recursive: false });
    await page.addInitScript(({ edits, marks, target }) => {
      const membership: unknown[] = [];
      Reflect.set(window, "__hallMembership", membership);
      const captures: { requested: number; step: number; frame: number; particlePixels: number; png: string }[] = [];
      Reflect.set(window, "__hallFrames", captures);
      if (marks.length) {
        let nextMark = 0;
        const raf = window.requestAnimationFrame.bind(window);
        window.requestAnimationFrame = callback => raf(time => {
          const previous = window.__engineV2?.frames.at(-1)?.frame;
          callback(time);
          const latest = window.__engineV2?.frames.at(-1);
          if (!latest || latest.frame === previous || nextMark === marks.length || latest.step < marks[nextMark]) return;
          const layers = document.querySelectorAll<HTMLCanvasElement>(".sprengplatz canvas");
          if (layers.length !== 2) throw new Error("Expected product WebGPU and particle canvases");
          const gpu = layers[0], particles = layers[1];
          const composed = new OffscreenCanvas(gpu.width, gpu.height);
          const ctx = composed.getContext("2d")!;
          ctx.drawImage(gpu, 0, 0);
          let particlePixels = 0;
          if (particles.width && particles.height) {
            const overlay = new OffscreenCanvas(480, 270).getContext("2d", { willReadFrequently: true })!;
            overlay.drawImage(particles, 0, 0, 480, 270);
            const rgba = overlay.getImageData(0, 0, 480, 270).data;
            for (let index = 3; index < rgba.length; index += 4) if (rgba[index]) particlePixels++;
            ctx.drawImage(particles, 0, 0, gpu.width, gpu.height);
          }
          const requested = marks[nextMark++];
          const capture = { requested, step: latest.step, frame: latest.frame, particlePixels, png: "" };
          captures.push(capture);
          void composed.convertToBlob().then(blob => {
            const reader = new FileReader();
            reader.onload = () => { capture.png = String(reader.result).split(",")[1]; };
            reader.readAsDataURL(blob);
          });
        });
      }
      const Original = window.Worker;
      window.Worker = class extends Original {
        constructor(url: string | URL, options?: WorkerOptions) {
          super(url, options);
          if (!String(url).includes("simulation.worker")) return;
          const send = this.postMessage.bind(this);
          this.postMessage = (data: unknown, transfer?: StructuredSerializeOptions | Transferable[]) => {
            const message = data as { type?: string };
            const signal = message.type === "start" ? { ...message, recordReplay: true,
              ...(edits.length ? { scheduledEdits: edits, stateHashStep: target } : {}) } : data;
            if (Array.isArray(transfer)) send(signal, transfer);
            else send(signal, transfer);
          };
          Reflect.set(window, "__hallCapture", () => this.postMessage({ type: "capture-replay" }));
          this.addEventListener("message", ({ data }: MessageEvent<WorkerUpdate>) => {
            if (data.type !== "step") return;
            const { bodyIds, bodyOrigins, bodyOffsets, bodyCells, removedIds, blockKeys,
              particleCellCounts, particleMaterialIds } = data.changes;
            const { ids, poses, sleeping } = data.states;
            membership.push({
              step: data.report.step, terrainBlocks: Array.from(blockKeys), removed: Array.from(removedIds),
              bodies: Array.from(bodyIds, (id, index) => ({
                id, origin: Array.from(bodyOrigins.subarray(index * 3, index * 3 + 3)),
                members: Array.from(bodyCells.subarray(bodyOffsets[index] * 3, bodyOffsets[index + 1] * 3)),
              })),
              particles: Array.from(particleCellCounts, (cells, index) => ({ cells, material: particleMaterialIds[index] })),
              stateIds: Array.from(ids), poses: Array.from(poses), sleeping: Array.from(sleeping),
            });
          });
        }
      };
    }, { edits: scene.edits, marks, target: scene.target });
    await page.goto("/?engineV2=einsturz&bauwerk=halle&measure=1&simd=1&kernThreads=0");
    await page.bringToFront();
    const button = page.getByRole("button", { name: "Explosion auslösen" });
    await expect(button).toBeEnabled({ timeout: 60_000 });
    await page.waitForFunction(() => window.__engineV2?.frames.some(frame => frame.gpu && frame.step > 0),
      undefined, { timeout: 30_000 });
    const pictures: { name: string; before: number | undefined; after: number | undefined; marker?: number }[] = [];
    async function picture(name: string, marker?: number) {
      const shown = () => page.evaluate(() => {
        const frames = window.__engineV2!.frames;
        for (let index = frames.length - 1; index >= 0; index--) {
          if (frames[index].completedAt !== undefined) return frames[index].step;
        }
      });
      const before = await shown();
      await writeFile(join(folder, `${name}.png`), await page.screenshot(), { flag: "wx" });
      pictures.push({ name, before, after: await shown(), marker });
    }
    await picture("vorher");
    if (scene.blast) {
      await button.click();
      for (const mark of ["release", "impact"] as const) {
        const handle = await page.waitForFunction(mark => {
          const probe = window.__engineV2!;
          if (probe.fatal) throw new Error(probe.fatal);
          const step = probe.steps.find(({ report }) => mark === "release" ? report.releasedBodies > 0
            : report.impactBodyFragments > 0 || report.pendingImpactCells > 0)?.report.step;
          return step && probe.frames.some(frame => frame.gpu && frame.step >= step) ? step
            : (probe.steps.at(-1)?.report.step ?? 0) >= 240 ? -1 : false;
        }, mark, { polling: 20, timeout: 25_000 });
        const marker = Number(await handle.jsonValue());
        await picture(mark === "release" ? "freigabe" : "aufprall", marker);
      }
    }
    const { target } = scene;
    await page.waitForFunction(target => {
      const probe = window.__engineV2!;
      if (probe.fatal) throw new Error(probe.fatal);
      return (probe.steps.at(-1)?.report.step ?? 0) >= target;
    }, target, { timeout: 160_000 });
    const after = scene.edits.length ? target - 1 : await page.evaluate(() => {
      const step = window.__engineV2!.steps.at(-1)!.report.step;
      (Reflect.get(window, "__hallCapture") as () => void)();
      return step;
    });
    await page.waitForFunction(after => window.__engineV2?.steps.some(({ report }) => report.step > after && report.stateHash),
      after, { timeout: 10_000 });
    await picture("ende");
    if (marks.length) {
      await page.waitForFunction(count => (Reflect.get(window, "__hallFrames") as { png: string }[])
        .filter(capture => capture.png).length === count, marks.length, { timeout: 15_000 });
      const captured = await page.evaluate(() => Reflect.get(window, "__hallFrames") as
        { requested: number; step: number; frame: number; particlePixels: number; png: string }[]);
      const presentation = await page.evaluate(() => window.__engineV2!.frames);
      const frameImages = [];
      for (const { png, ...marker } of captured) {
        const name = `ziel-${marker.requested}-frame-${marker.step}.png`;
        await writeFile(join(folder, name), Buffer.from(png, "base64"), { flag: "wx" });
        frameImages.push({ ...marker, name, gpu: presentation.find(frame => frame.frame === marker.frame)?.gpu });
      }
      await writeFile(join(folder, "bilder.json"), JSON.stringify(frameImages, null, 2) + "\n", { flag: "wx" });
    }
    const data = await page.evaluate(after => {
      const { steps, frames, inputs, fatal, core, adapter, timeScale } = window.__engineV2!;
      const last = steps.find(({ report }) => report.step > after && report.stateHash)!.report as CoreReport;
      const membership = Reflect.get(window, "__hallMembership") as { step: number }[];
      return { inputs, fatal, core, adapter, endReplay: last.replay, steps: steps.slice(0, last.step),
        membership: membership.slice(0, last.step), frames: frames.filter(frame => frame.gpu && frame.step <= last.step),
        timeScale, visible: document.visibilityState === "visible" };
    }, after);
    const { steps, membership, frames, timeScale, ...start } = data;
    await writeFile(join(folder, "lauf.json"), JSON.stringify({
      ...start, begin, finishedAt: new Date().toISOString(), pictures, route: page.url(), chrome: browser.version(),
    }, null, 2) + "\n", { flag: "wx" });
    await writeFile(join(folder, "schritte.json.gz"), gzipSync(JSON.stringify({ steps, membership, frames, timeScale })), { flag: "wx" });
    expectRx7900Xtx(start.adapter);
    expect(start).toMatchObject({ visible: true, core: { simd: true, threads: 0, reason: "address" } });
    expect(start.endReplay?.wasmSha256).toBe(process.env.HESTIA_LIMITS_EXPECTED_WASM_SHA256);
    expect(start.inputs.map(input => input.kind)).toEqual(scene.blast ? ["structure-blast"] : []);
    if (scene.edits.length) {
      const archived = await readFile(join(out, "..", "..", "abnahme-rx", scene.id, "simd-0t-1.json"), "utf8");
      if (plan) {
        expect(start.endReplay?.commands).toEqual(JSON.parse(archived).endReplay.commands);
        expect(start.endReplay?.endStep).toBe(scene.target);
        expect(start.endReplay?.stateHash).toBe(plan.stateHash);
      } else {
        expect(start.endReplay).toEqual(JSON.parse(archived).endReplay);
      }
    } else {
      expect(start.endReplay?.commands.map(({ kind }) => kind)).toEqual(scene.blast ? ["structure-blast"] : []);
    }
    expect(membership.length).toBe(steps.length);
    expect(frames.length).toBeGreaterThan(0);
    expect(steps.at(-1)?.report.step).toBeGreaterThanOrEqual(target);
  });
}
