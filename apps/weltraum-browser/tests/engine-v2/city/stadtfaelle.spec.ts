import { expect } from "@playwright/test";
import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { test } from "../covered-page";
import { expectRx7900Xtx } from "../rx-adapter";
import { summarizeCityRun } from "./cityRunMetrics";
import { cityCases, cityRestSteps, cityScheduledEdits, type CityCaseId } from "../../../src/engine-v2/stadtblock/faelle";

// Software mode (HESTIA_CITY_SOFT=1) renders with SwiftShader in a small window. Its images and times are no RX 7900 XTX evidence.
const soft = process.env.HESTIA_CITY_SOFT === "1";
const reference = fileURLToPath(new URL("../../../../../docs/hestia/engine-v2/phase-3/3.3/faelle/", import.meta.url));
// Imageless mode (HESTIA_CITY_BILDLOS=1, dev server only) drives the normal simulation worker with the city WASM directly.
// It is the fallback where the renderer cannot start, for example on SwiftShader.
const imageless = process.env.HESTIA_CITY_BILDLOS === "1";
const restHash = "6f76970cfcf45fd7";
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
  particleCells: number; removed: number; unspawned: number; released: number; bodyCount: number; active: number;
  queue: number; hash?: string;
}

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

const rows = (page: import("@playwright/test").Page) => page.evaluate(() => window.__engineV2!.steps.map(({ report: r, startedAt, endedAt }) => ({
  step: r.step, totalMs: r.totalMs, physicsMs: r.physicsMs, callMs: endedAt - startedAt, initial: r.initialCells,
  terrain: r.terrainCells, bodyCells: r.bodyCells, particleCells: r.particleCells, removed: r.directRemovedCellsTotal,
  unspawned: r.unspawnedCells, released: r.stabilityReleasedCells, bodyCount: r.bodyCount, active: r.activeBodies,
  queue: r.releaseQueueLength, hash: (r as { stateHash?: string }).stateHash,
})));

function balance(list: Row[]) {
  return list.filter(r => r.initial !== r.terrain + r.bodyCells + r.particleCells + r.removed + r.unspawned)
    .map(r => ({ step: r.step, initial: r.initial, sum: r.terrain + r.bodyCells + r.particleCells + r.removed + r.unspawned }));
}

for (const variant of ["scalar", "simd"] as const) {
  for (const id of ["ruhe", ...Object.keys(cityCases)] as ("ruhe" | CityCaseId)[]) {
    test(`Stadtfall ${id} ${variant}`, async ({ page }, testInfo) => {
      test.setTimeout(1_800_000);
      const spec = id === "ruhe" ? undefined : cityCases[id];
      const folder = `${reference}${id}/${imageless ? "software-bildlos/" : soft ? "software/" : ""}`;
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
          const base = `/src/engine-v2/city/${variant}/`;
          worker.postMessage({ type: "start", wasmUrl: new URL(base + "hestia_core.js", location.href).href,
            wasmBinaryUrl: new URL(base + "hestia_core_bg.wasm", location.href).href, terrain: "stadtblock", haufenCount: 200,
            measure: true, manualSteps: true, scheduledEdits: edits, stateHashStep: hashStep });
        }, { variant, edits: spec ? cityScheduledEdits(id as CityCaseId) : [], hashStep: spec?.steps ?? cityRestSteps });
        await page.waitForFunction(() => { const probe = Reflect.get(window, "__engineV2") as unknown as { ready: boolean; fatal?: string }; return probe.ready || probe.fatal; }, undefined, { timeout: 240_000 });
      } else {
        await page.goto(`/?engineV2=stadtblock&measure=1&stadtfall=${id}&stadtschritt=hand&simd=${variant === "simd" ? 1 : 0}`);
        await page.waitForFunction(() => document.querySelector(".sprengplatz[data-state=ready], .sprengplatz[data-state=error]"),
          undefined, { timeout: 240_000 });
      }
      expect(await page.evaluate(() => window.__engineV2?.fatal)).toBeUndefined();
      const adapter = imageless ? undefined : await page.evaluate(() => window.__engineV2?.adapter);
      if (!soft && process.env.HESTIA_V2_GPU === "rx") expectRx7900Xtx(adapter);
      const pictures: { name: string; step: number; file: string }[] = [];
      const take = async (name: string, step: number) => {
        const file = `${variant}-${name}.png`;
        await advance(page, step);
        if (imageless) return;
        await picture(page, step, `${folder}${file}`);
        pictures.push({ name, step, file });
      };

      const first = spec?.shots[0].step ?? 0;
      const lastShot = spec?.shots.at(-1)?.step ?? 0;
      let endStep = id === "ruhe" ? cityRestSteps : spec!.steps;
      let endHash: { step: number; hash: string } | undefined;
      if (spec) {
        await take("vorher", first - 1);
        await take("nach-1", first);
        await take("nach-30", first + 29);
        await take("nach-120", first + 119);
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
      const list = await rows(page);
      expect(list.map(r => r.step)).toEqual(Array.from({ length: list.length }, (_, i) => i + 1));
      const violations = balance(list);
      const fixed = list.find(r => r.step === (id === "ruhe" ? cityRestSteps : spec!.steps));
      const lastRow = list.at(-1)!;

      // The shared run checker validates the core rows (cell balance every step) and computes the timings.
      let run: ReturnType<typeof summarizeCityRun> | undefined, runError: string | undefined;
      try {
        run = summarizeCityRun(list.map(r => ({ step: r.step, totalMs: r.totalMs, physicsMs: r.physicsMs, stateHash: r.hash,
          initialCells: r.initial, terrainCells: r.terrain, bodyCells: r.bodyCells, particleCells: r.particleCells,
          directRemovedCellsTotal: r.removed, unspawnedCells: r.unspawned, activeBodies: r.active, bodyCount: r.bodyCount })),
        [], list.length, list[0].initial);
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
        fall: id, objekt: spec?.object ?? "Ruhelauf ohne Eingriff", bauart: variant, software: soft || imageless, ohneBild: imageless,
        hinweis: soft ? "Software-Renderer (SwiftShader). Bilder und Zeiten sind kein Beleg fuer die RX 7900 XTX." : undefined,
        adapter, viewport: page.viewportSize(), schrittweise: "Schritte laufen von Hand hintereinander, nicht im 60-Hz-Takt.",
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
          schlechtesteSekunde: run && { abSchritt: run.worstSimulatedSecond.firstStep, summeMs: run.worstSimulatedSecond.totalCoreMs } },
        pruefungLaufdaten: runError ?? "ok",
        keinKoerperWachAbSchritt: spec ? quietFrom(r => r.active === 0 && r.queue === 0) : null,
        keineKoerperUndPartikelAbSchritt: spec ? quietFrom(r => r.active === 0 && r.queue === 0 && r.particleCells === 0) : null,
        pruefsumme: fixed?.hash ? { schritt: fixed.step, hash: fixed.hash } : null, pruefsummeEnde: endHash ?? null,
        bilder: pictures,
        verlauf: { schritt: list.map(r => r.step), gesamtMs: list.map(r => r.totalMs), physikMs: list.map(r => r.physicsMs),
          koerperzellen: list.map(r => r.bodyCells), partikelzellen: list.map(r => r.particleCells), koerper: list.map(r => r.bodyCount),
          wach: list.map(r => r.active) },
        seitenfehler: errors,
      };
      await writeFile(`${folder}${variant}.json`, JSON.stringify(result, null, 1));
      testInfo.annotations.push({ type: "ergebnis", description: `${id} ${variant}: Bilanz ${result.zellbilanz.ok ? "ok" : "VERLETZT"}` });

      expect(runError, "Laufdaten").toBeUndefined();
      expect(errors).toEqual([]);
      expect(violations, "Zellbilanz in jedem Schritt").toEqual([]);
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

test("Stadtblock: normaler Mausklick setzt die normale Kugel", async ({ page }) => {
  test.skip(imageless, "Needs the renderer.");
  test.setTimeout(600_000);
  await page.goto("/?engineV2=stadtblock&measure=1&simd=1");
  await page.waitForFunction(() => document.querySelector(".sprengplatz[data-state=ready], .sprengplatz[data-state=error]"),
    undefined, { timeout: 240_000 });
  expect(await page.evaluate(() => window.__engineV2?.fatal)).toBeUndefined();
  await expect(page.getByRole("button", { name: "Kugelexplosion" })).toBeVisible();
  const { width, height } = page.viewportSize()!;
  await page.getByLabel("Stadtblock", { exact: true }).click({ position: { x: width / 2, y: height / 2 } });
  await page.waitForFunction(() => window.__engineV2!.inputs.length > 0 &&
    window.__engineV2!.steps.some(({ report }) => report.directRemovedCellsTotal > 0), undefined, { timeout: 120_000 });
  const input = await page.evaluate(() => window.__engineV2!.inputs[0]);
  expect(input.kind).toBe("sphere");
});
