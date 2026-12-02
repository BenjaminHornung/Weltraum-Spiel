import { expect } from "@playwright/test";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "../covered-page";
import { expectRx7900Xtx } from "../rx-adapter";
import { summarizeCityRun } from "./cityRunMetrics";
import { cityCases, cityRestSteps, cityScheduledEdits, type CityCaseId } from "../../../src/engine-v2/stadtblock/faelle";
import type { EngineReplay } from "../../../src/engine-v2/simulation.worker";

// Software mode (HESTIA_CITY_SOFT=1) renders with SwiftShader in a small window. Its images and times are no RX 7900 XTX evidence.
const soft = process.env.HESTIA_CITY_SOFT === "1";
const reference = fileURLToPath(new URL("../../../../../docs/hestia/engine-v2/phase-3/3.3/faelle/", import.meta.url));
// Imageless mode (HESTIA_CITY_BILDLOS=1, dev server only) drives the normal simulation worker with the city WASM directly.
// It is the fallback where the renderer cannot start, for example on SwiftShader.
const imageless = process.env.HESTIA_CITY_BILDLOS === "1";
const rx = !soft && !imageless && process.env.HESTIA_V2_GPU === "rx";
const integration = process.env.HESTIA_CITY_OUT;
const matrix = process.env.HESTIA_CITY_MATRIX === "1";
const threadCounts = (process.env.HESTIA_CITY_THREADS ?? "0").split(",");
if (threadCounts.some(value => !["0", "1", "2", "4", "6"].includes(value))) throw new Error("Invalid city thread count");
const takePictures = !imageless && !matrix;
const restHash = "7fd9c552ee0ef1b9";
const cityCells = 2_946_022;
// Native reference values of the planner (directly removed cells, cells released by the standing rule).
const planner: Record<CityCaseId, { removed: number; released?: number }> = {
  F1: { removed: 612 }, F2: { removed: 890 }, F3: { removed: 776 }, F4: { removed: 1730, released: 83516 },
  F5: { removed: 5241 }, F6: { removed: 1219 },
};

if (soft) {
  test.use({ headless: true, viewport: { width: 640, height: 360 }, launchOptions: {
    executablePath: process.env.WELTRAUM_PLAYWRIGHT_EXECUTABLE_PATH ?? "/opt/pw-browsers/chromium",
    args: ["--enable-unsafe-webgpu", "--enable-features=Vulkan", "--use-angle=swiftshader", "--use-vulkan=swiftshader",
      "--ignore-gpu-blocklist", "--no-sandbox"],
  } });
}

if (soft) {
  // SwiftShader reports timestamp queries but aborts their readback. The software run measures without GPU timestamps.
  test.beforeEach(async ({ page }) => {
    await page.addInitScript(() => {
      const request = GPU.prototype.requestAdapter;
      GPU.prototype.requestAdapter = async function (this: GPU, ...args) {
        const adapter = await request.apply(this, args);
        if (adapter) {
          const features = new Set(adapter.features);
          features.delete("timestamp-query");
          Object.defineProperty(adapter, "features", { value: features });
        }
        return adapter;
      };
    });
  });
}

interface Row {
  step: number; totalMs: number; physicsMs: number; callMs: number; initial: number; terrain: number; bodyCells: number;
  particleCells: number; removed: number; implicitLost: number; unspawned: number; released: number; bodyCount: number; active: number;
  queue: number; hash?: string;
  phases?: Record<Phase, number>;
}

const phases = ["generateMs", "applyMs", "connectivityMs", "stabilityMs", "formationMs", "rapierTransferMs",
  "directEditsMs", "damageMs", "searchSetupMs", "queueDisconnectedMs", "invalidateReleasesMs", "releaseMs",
  "releaseColliderMs", "returnMs", "returnColliderMs", "physicsStepMs", "physicsSweepMs", "impactObservationMs",
  "penetrationCheckMs"] as const;
type Phase = typeof phases[number];

const percentile = (sorted: number[], p: number) => sorted[Math.max(0, Math.ceil(sorted.length * p) - 1)];
function summary(values: number[]) {
  const sorted = [...values].sort((a, b) => a - b);
  return { p50: percentile(sorted, 0.5), p95: percentile(sorted, 0.95), p99: percentile(sorted, 0.99), max: sorted.at(-1) };
}

async function advance(page: import("@playwright/test").Page, to: number) {
  for (;;) {
    const have = await page.evaluate(() => {
      const probe = window.__engineV2!;
      if (probe.fatal) throw new Error(probe.fatal);
      return probe.steps.at(-1)?.report.step ?? 0;
    });
    if (have >= to) return;
    const count = Math.min(to - have, 30);
    await page.evaluate(({ count, target }) => new Promise<void>((resolve, reject) => {
      const probe = window.__engineV2!;
      const step = Reflect.get(window, "__stadtblockStep") as () => void;
      for (let i = 0; i < count; i++) step();
      const check = () => {
        if (probe.fatal) reject(new Error(probe.fatal));
        else if ((probe.steps.at(-1)?.report.step ?? 0) >= target) resolve();
        else setTimeout(check, 4);
      };
      check();
    }), { count, target: have + count });
  }
}

async function picture(page: import("@playwright/test").Page, step: number, path: string) {
  await page.waitForFunction(step => window.__engineV2!.frames.some(frame => frame.step === step && frame.completedAt !== undefined),
    step, { timeout: 120_000, polling: 50 });
  await page.screenshot({ path });
}

const rows = (page: import("@playwright/test").Page, includePhases = false): Promise<Row[]> => page.evaluate(fields => window.__engineV2!.steps.map(({ report: r, startedAt, endedAt }) => ({
  step: r.step, totalMs: r.totalMs, physicsMs: r.physicsMs, callMs: endedAt - startedAt, initial: r.initialCells,
  terrain: r.terrainCells, bodyCells: r.bodyCells, particleCells: r.particleCells, removed: r.directRemovedCellsTotal,
  implicitLost: r.implicitLostCellsTotal, unspawned: r.unspawnedCells, released: r.stabilityReleasedCells,
  bodyCount: r.bodyCount, active: r.activeBodies,
  queue: r.releaseQueueLength, hash: r.stateHash,
  phases: fields.length ? Object.fromEntries(fields.map(field => [field, (r as typeof r & Record<Phase, number>)[field]])) as Record<Phase, number> : undefined,
})), includePhases ? phases : []);

function balance(list: Row[]) {
  return list.map(r => ({ step: r.step, initial: r.initial,
    sum: r.terrain + r.bodyCells + r.particleCells + r.removed + r.implicitLost + r.unspawned }))
    .filter(r => r.initial !== r.sum);
}

for (const threads of threadCounts) for (const variant of ["scalar", "simd"] as const) {
  for (const id of ["ruhe", ...Object.keys(cityCases)] as ("ruhe" | CityCaseId)[]) {
    test(`Stadtfall ${id} ${variant}${integration ? ` ${threads}T` : ""}`, async ({ page }, testInfo) => {
      test.setTimeout(1_800_000);
      const spec = id === "ruhe" ? undefined : cityCases[id];
      const folder = integration ? join(integration, id) + "/" :
        `${reference}${id}/${imageless ? "software-bildlos/" : soft ? "software/" : rx ? "rx/" : ""}`;
      const buildName = integration ? `${variant}-${threads}t` : variant;
      const runName = rx || integration ? `${buildName}-${testInfo.repeatEachIndex + 1}` : buildName;
      await mkdir(folder, { recursive: true });
      const errors: string[] = [];
      page.on("pageerror", error => errors.push(String(error)));
      if (imageless) {
        await page.goto("/src/engine-v2/city/city-block.json");
        await page.evaluate(({ variant, edits, hashStep }) => {
          const probe = { steps: [] as unknown[], frames: [] as unknown[], inputs: [] as unknown[], fatal: undefined as string | undefined, ready: false };
          Reflect.set(window, "__engineV2", probe);
          const worker = new Worker("/src/engine-v2/simulation.worker.ts", { type: "module" });
          worker.onerror = event => { probe.fatal = event.message; };
          worker.onmessage = ({ data }) => {
            if (data.type === "error") probe.fatal = data.message;
            else if (data.type === "ready") probe.ready = true;
            else if (data.type === "step") probe.steps.push({ report: data.report, startedAt: data.startedAt, endedAt: data.endedAt });
          };
          Reflect.set(window, "__stadtblockStep", () => worker.postMessage({ type: "advance-step" }));
          Reflect.set(window, "__stadtblockCapture", () => worker.postMessage({ type: "capture-replay" }));
          const base = `/engine-v2/${variant}/`;
          worker.postMessage({ type: "start", wasmUrl: new URL(base + "hestia_core.js", location.href).href,
            terrain: "stadtblock", haufenCount: 200,
            measure: true, manualSteps: true, scheduledEdits: edits, stateHashStep: hashStep });
        }, { variant, edits: spec ? cityScheduledEdits(id as CityCaseId) : [], hashStep: spec?.steps ?? cityRestSteps });
        await page.waitForFunction(() => { const probe = Reflect.get(window, "__engineV2") as unknown as { ready: boolean; fatal?: string }; return probe.ready || probe.fatal; }, undefined, { timeout: 240_000 });
      } else {
        await page.goto(`/?engineV2=stadtblock&measure=1&stadtfall=${id}&stadtschritt=hand&simd=${variant === "simd" ? 1 : 0}&kernThreads=${threads}`);
        await page.waitForFunction(() => document.querySelector(".sprengplatz[data-state=ready], .sprengplatz[data-state=error]"),
          undefined, { timeout: 240_000 });
      }
      expect(await page.evaluate(() => window.__engineV2?.fatal)).toBeUndefined();
      const adapter = imageless ? undefined : await page.evaluate(() => window.__engineV2?.adapter);
      const core = imageless ? undefined : await page.evaluate(() => window.__engineV2?.core);
      if (!imageless) expect(core).toMatchObject({ simd: variant === "simd", threads: Number(threads), reason: "address" });
      if (rx) {
        expectRx7900Xtx(adapter);
        expect(adapter?.timestampQuery).toBe(true);
        expect(await page.evaluate(() => document.visibilityState)).toBe("visible");
      }
      const pictures: { name: string; step: number; file: string }[] = [];
      const take = async (name: string, step: number) => {
        const file = `${runName}-${name}.png`;
        await advance(page, step);
        if (!takePictures) return;
        await picture(page, step, `${folder}${file}`);
        pictures.push({ name, step, file });
      };

      const first = spec?.shots[0].step ?? 0;
      const lastShot = spec?.shots.at(-1)?.step ?? 0;
      let endStep = id === "ruhe" ? cityRestSteps : spec!.steps;
      let endHash: { step: number; hash: string } | undefined;
      if (spec && takePictures) {
        await take("vorher", first - 1);
        await take("nach-1", first);
        await take("nach-30", first + 29);
        await take("nach-120", first + 119);
      } else if (!spec && rx && takePictures) {
        await take("start", 0);
        await take("schritt-1", 1);
        await take("schritt-30", 30);
        await take("schritt-119", cityRestSteps - 1);
      }
      await advance(page, endStep);
      if (id === "F4") {
        // Continue until no body is awake any more, at most to the limit. Then read the hash of the next step.
        for (;;) {
          const last = (await rows(page)).at(-1)!;
          if ((last.step > lastShot && last.active === 0 && last.queue === 0) || last.step >= spec!.limitSteps) break;
          await advance(page, Math.min(last.step + 30, spec!.limitSteps));
        }
        const stopped = (await rows(page)).at(-1)!.step;
        await page.evaluate(() => (Reflect.get(window, "__stadtblockCapture") as () => void)());
        await advance(page, stopped + 1);
        endStep = stopped + 1;
        const capturedRow = (await rows(page)).at(-1)!;
        if (capturedRow.hash) endHash = { step: capturedRow.step, hash: capturedRow.hash };
      }
      await take("ende", endStep);
      if (rx) {
        await page.waitForFunction(step => window.__engineV2!.frames.some(frame => frame.step === step && frame.gpu),
          endStep, { timeout: 15_000 });
      }
      const frames = imageless ? [] : await page.evaluate(end => {
        const firstFrameAtStep = new Map<number, { frame: number; step: number; frameMs: number | null }>();
        for (const { frame, step, gpu } of window.__engineV2!.frames) {
          if (step < 1 || step > end) continue;
          const previous = firstFrameAtStep.get(step);
          if (!previous || (previous.frameMs === null && gpu)) firstFrameAtStep.set(step, { frame, step, frameMs: gpu?.frameMs ?? null });
        }
        return [...firstFrameAtStep.values()];
      }, endStep);
      const list = await rows(page, id === "F4");
      const recording = integration ? await page.evaluate(() => {
        const row = window.__engineV2!.steps.at(-1)?.report;
        return (row as (typeof row & { replay?: EngineReplay }))?.replay;
      }) : undefined;
      expect(list.map(r => r.step)).toEqual(Array.from({ length: list.length }, (_, i) => i + 1));
      const violations = balance(list);
      const fixed = list.find(r => r.step === (id === "ruhe" ? cityRestSteps : spec!.steps));
      const lastRow = list.at(-1)!;

      // The shared run checker validates the core rows (cell balance every step) and computes the timings.
      let run: ReturnType<typeof summarizeCityRun> | undefined, runError: string | undefined;
      try {
        run = summarizeCityRun(list.map(r => ({ step: r.step, totalMs: r.totalMs, physicsMs: r.physicsMs, stateHash: r.hash,
          initialCells: r.initial, terrainCells: r.terrain, bodyCells: r.bodyCells, particleCells: r.particleCells,
          directRemovedCellsTotal: r.removed, implicitLostCellsTotal: r.implicitLost, unspawnedCells: r.unspawned,
          activeBodies: r.active, bodyCount: r.bodyCount })),
        frames, endStep, cityCells);
      } catch (error) { runError = String(error); }
      const quietFrom = (test: (r: Row) => boolean) => {
        let from: number | null = null;
        for (const row of list) {
          if (row.step <= lastShot) continue;
          if (test(row)) from ??= row.step;
          else from = null;
        }
        return from;
      };
      const result = {
        fall: id, objekt: spec?.object ?? "Ruhelauf ohne Eingriff", bauart: variant, wiederholung: testInfo.repeatEachIndex + 1,
        software: soft || imageless, ohneBild: imageless,
        hinweis: soft ? "Software-Renderer (SwiftShader). Bilder und Zeiten sind kein Beleg fuer die RX 7900 XTX." : undefined,
        adapter, core, recording, viewport: page.viewportSize(), schrittweise: "Schritte laufen von Hand hintereinander, nicht im 60-Hz-Takt.",
        eingriffe: spec?.shots.map(s => ({ ...s, impuls: 2 })) ?? [], schritte: lastRow.step,
        zellbilanz: { ok: violations.length === 0, anfang: list[0].initial, verstoesse: violations.slice(0, 20), verstoesseGesamt: violations.length },
        endstand: { schritt: lastRow.step, gelaende: lastRow.terrain, koerperzellen: lastRow.bodyCells, partikelzellen: lastRow.particleCells,
          direktEntfernt: lastRow.removed, nichtErzeugt: lastRow.unspawned, koerper: lastRow.bodyCount,
          standregelGeloesteZellen: list.reduce((sum, r) => sum + r.released, 0),
          maxKoerper: Math.max(...list.map(r => r.bodyCount)), maxWach: Math.max(...list.map(r => r.active)),
          maxKoerperzellen: Math.max(...list.map(r => r.bodyCells)), maxPartikelzellen: Math.max(...list.map(r => r.particleCells)) },
        // Scalar and SIMD may diverge in the physics after the first hit, so this is a comparison, not a pass condition.
        vergleichPlaner: spec ? { direktEntfernt: planner[id as CityCaseId].removed, geloest: planner[id as CityCaseId].released ?? 0,
          direktEntferntGleich: lastRow.removed === planner[id as CityCaseId].removed } : undefined,
        schrittzeit: { gesamtMs: run?.coreMs, physikMs: run?.physicsMs, aufrufMs: summary(list.map(r => r.callMs)),
          schritteUeber16_7Ms: run?.stepsOver16_7Ms,
          schlechtesteSekunde: run && { abSchritt: run.worstSimulatedSecond.firstStep, bisSchritt: run.worstSimulatedSecond.lastStep,
            summeMs: run.worstSimulatedSecond.totalCoreMs } },
        gpu: { zeitMs: run?.gpuMs, fehlendeZeitstempel: run?.missingGpuFrames, bilder: frames },
        teilzeiten: id === "F4" ? Object.fromEntries(phases.map(phase => {
          const values = list.map(row => row.phases![phase]);
          expect(values.every(value => Number.isFinite(value) && value >= 0), phase).toBe(true);
          return [phase, { ...summary(values), jeSchritt: values }];
        })) : undefined,
        pruefungLaufdaten: runError ?? "ok",
        keinKoerperWachAbSchritt: quietFrom(r => r.active === 0 && r.queue === 0),
        keineKoerperUndPartikelAbSchritt: spec ? quietFrom(r => r.active === 0 && r.queue === 0 && r.particleCells === 0) : null,
        pruefsumme: fixed?.hash ? { schritt: fixed.step, hash: fixed.hash } : null,
        pruefsummeEnde: endHash ?? (lastRow.hash ? { schritt: lastRow.step, hash: lastRow.hash } : null),
        bilder: pictures,
        verlauf: { schritt: list.map(r => r.step), gesamtMs: list.map(r => r.totalMs), physikMs: list.map(r => r.physicsMs),
          koerperzellen: list.map(r => r.bodyCells), partikelzellen: list.map(r => r.particleCells), koerper: list.map(r => r.bodyCount),
          wach: list.map(r => r.active), gelaende: list.map(r => r.terrain), direktEntfernt: list.map(r => r.removed),
          implizitVerloren: list.map(r => r.implicitLost),
          nichtErzeugt: list.map(r => r.unspawned), geloest: list.map(r => r.released), warteschlange: list.map(r => r.queue) },
        seitenfehler: errors,
      };
      const { verlauf, teilzeiten, ...summaryOnly } = result;
      await writeFile(`${folder}${runName}.json`, JSON.stringify(matrix ? summaryOnly : { ...summaryOnly, verlauf, teilzeiten }, null, 1));
      testInfo.annotations.push({ type: "ergebnis", description: `${id} ${variant}: Bilanz ${result.zellbilanz.ok ? "ok" : "VERLETZT"}` });

      expect(runError, "Laufdaten").toBeUndefined();
      expect(errors).toEqual([]);
      expect(violations, "Zellbilanz in jedem Schritt").toEqual([]);
      if (rx) {
        expect(pictures).toHaveLength(takePictures ? 5 : 0);
        expect(run?.gpuMs?.p50).toBeGreaterThan(0);
        expect(result.pruefsummeEnde?.hash).toMatch(/^[0-9a-f]{16}$/);
        if (testInfo.repeatEachIndex > 0) {
          const previous: typeof result = JSON.parse(await readFile(`${folder}${buildName}-1.json`, "utf8"));
          expect(result.pruefsumme, "Prüfsumme am festen Schritt").toEqual(previous.pruefsumme);
          expect(result.pruefsummeEnde, "Prüfsumme am Ende").toEqual(previous.pruefsummeEnde);
        }
      }
      if (integration && !imageless) {
        expect(recording?.stateHash).toBe(result.pruefsummeEnde?.hash);
        expect(recording?.threads).toBe(Number(threads));
      }
      if (id === "ruhe") {
        for (const row of list) {
          expect(row.terrain).toBe(cityCells);
          expect(row.bodyCount + row.particleCells + row.removed).toBe(0);
        }
        expect(fixed?.hash).toBe(restHash);
      } else {
        expect(fixed?.hash).toMatch(/^[0-9a-f]{16}$/);
      }
    });
  }
}

test("Stadtblock F4 im normalen 60-Hz-Betrieb", async ({ page }, testInfo) => {
  test.skip(!integration, "Integration 2 measurement output required.");
  test.setTimeout(240_000);
  const folder = join(integration!, "F4");
  await mkdir(folder, { recursive: true });
  await page.goto("/?engineV2=stadtblock&measure=1&stadtfall=F4&simd=1&kernThreads=6");
  await page.waitForFunction(() => document.querySelector(".sprengplatz[data-state=ready], .sprengplatz[data-state=error]"));
  const initial = await page.evaluate(() => ({
    adapter: window.__engineV2?.adapter, core: window.__engineV2?.core, fatal: window.__engineV2?.fatal,
    visibility: document.visibilityState,
  }));
  expect(initial.fatal).toBeUndefined();
  expect(initial.visibility).toBe("visible");
  expectRx7900Xtx(initial.adapter);
  expect(initial.core).toMatchObject({ simd: true, threads: 6, reason: "address" });
  await page.screenshot({ path: join(folder, "live-60hz-start.png") });
  await page.waitForFunction(() => window.__engineV2!.frames.some(frame => frame.step >= 149 && frame.completedAt), undefined, { timeout: 90_000 });
  await page.screenshot({ path: join(folder, "live-60hz-nach-120.png") });
  await page.waitForFunction(end => window.__engineV2!.fatal || window.__engineV2!.steps.some(item => item.report.step === end && item.report.stateHash),
    cityCases.F4.steps, { timeout: 120_000 });
  const list = (await rows(page, true)).slice(0, cityCases.F4.steps);
  const presentation = await page.evaluate(end => {
    const probe = window.__engineV2!;
    const step = probe.steps.find(item => item.report.step === end)!.report;
    return { fatal: probe.fatal, recording: (step as typeof step & { replay?: EngineReplay }).replay,
      intervals: probe.timeScale, frames: probe.frames.filter(frame => frame.step <= end) };
  }, cityCases.F4.steps);
  expect(presentation.fatal).toBeUndefined();
  expect(presentation.recording?.stateHash).toBe(list.at(-1)?.hash);
  expect(list).toHaveLength(cityCases.F4.steps);
  expect(list.map(row => row.step)).toEqual(Array.from({ length: cityCases.F4.steps }, (_, i) => i + 1));
  expect(balance(list)).toEqual([]);
  expect(presentation.frames.some(frame => frame.gpu && frame.step > 149)).toBe(true);
  await page.screenshot({ path: join(folder, "live-60hz-ende.png") });
  await writeFile(join(folder, "live-60hz.json"), JSON.stringify({ ...initial, ...presentation, steps: list }));
  testInfo.annotations.push({ type: "hash", description: list.at(-1)!.hash });
});

test("Stadtblock: normaler Mausklick setzt die normale Kugel", async ({ page }, testInfo) => {
  test.skip(imageless, "Needs the renderer.");
  test.setTimeout(600_000);
  await page.goto("/?engineV2=stadtblock&measure=1&simd=1");
  await page.waitForFunction(() => document.querySelector(".sprengplatz[data-state=ready], .sprengplatz[data-state=error]"),
    undefined, { timeout: 240_000 });
  expect(await page.evaluate(() => window.__engineV2?.fatal)).toBeUndefined();
  if (rx) expectRx7900Xtx(await page.evaluate(() => window.__engineV2?.adapter));
  await expect(page.getByRole("button", { name: "Kugelexplosion" })).toBeVisible();
  const { width, height } = page.viewportSize()!;
  await page.screenshot({ path: testInfo.outputPath("stadt-vor-linksklick.png") });
  // Front of Wohnhaus a in the normal overview, using a real canvas click.
  await page.getByLabel("Stadtblock", { exact: true }).click({ position: { x: width * 0.5291, y: height * 0.7910 } });
  await page.waitForFunction(() => window.__engineV2!.inputs.length > 0 &&
    window.__engineV2!.steps.some(({ report }) => report.directRemovedCellsTotal > 0), undefined, { timeout: 120_000 });
  const input = await page.evaluate(() => window.__engineV2!.inputs[0]);
  expect(input.kind).toBe("sphere");
  await page.waitForFunction(() => window.__engineV2!.frames.some(frame => frame.completedAt && frame.editSteps.length));
  await page.screenshot({ path: testInfo.outputPath("stadt-nach-linksklick.png") });
  await page.waitForFunction(() => {
    const steps = window.__engineV2!.steps;
    const hit = steps.find(({ edits }) => edits.includes("sphere"));
    return hit && steps.at(-1)!.report.step >= hit.report.step + 30;
  });
  await page.screenshot({ path: testInfo.outputPath("stadt-truemmer.png") });
  await writeFile(testInfo.outputPath("stadt-linksklick.json"), JSON.stringify(await page.evaluate(() => {
    const probe = window.__engineV2!;
    return { adapter: probe.adapter, input: probe.inputs[0], steps: probe.steps.map(({ report }) => ({
      step: report.step, removed: report.directRemovedCellsTotal, bodies: report.bodyCount, particleCells: report.particleCells,
    })) };
  }), null, 2));
});
