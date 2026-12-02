import { expect, test, type Page } from "@playwright/test";
import { createHash } from "node:crypto";
import { writeFile } from "node:fs/promises";
import { recordWorkerReplay, verifyWorkerReplay } from "./replay";
import { expectRx7900Xtx } from "./rx-adapter";
import { referenceScenes, type ReferenceSceneKind } from "../../src/engine-v2/referenceScenes";
import type { StepReport, WorkerCommand, WorkerUpdate } from "../../src/engine-v2/protocol";

interface ObservedStep {
  report: StepReport;
  createdIds: number[];
  removedIds: number[];
  largestBody?: { id: number; cells: number; position: number[]; tiltDegrees: number };
}

declare global {
  interface Window { __nextStructureStep?: () => Promise<ObservedStep> }
}

// Only the capture harness requests individual physics steps. The browser keeps presenting the
// same state until its GPU frame completes and Playwright has saved the compositor screenshot.
async function installStepControl(page: Page) {
  await page.addInitScript(() => {
    const post = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (this: Worker,
      ...args: [unknown, (Transferable[] | StructuredSerializeOptions)?]) {
      const command = args[0] as WorkerCommand;
      if (command?.type === "start" && command.measure && command.wasmUrl) {
        args[0] = { ...command, manualSteps: true };
        const cellsById = new Map<number, number>();
        window.__nextStructureStep = () => new Promise((resolve, reject) => {
          const receive = ({ data }: MessageEvent<WorkerUpdate>) => {
            if (data.type === "ready") return;
            this.removeEventListener("message", receive);
            if (data.type === "error") { reject(new Error(data.message)); return; }
            const { changes, states, report } = data;
            for (const id of changes.removedIds) cellsById.delete(id);
            changes.bodyIds.forEach((id, i) => cellsById.set(id, changes.bodyOffsets[i + 1] - changes.bodyOffsets[i]));
            let largestBody: ObservedStep["largestBody"];
            states.ids.forEach((id, i) => {
              const cells = cellsById.get(id);
              if (cells === undefined || (largestBody && largestBody.cells >= cells)) return;
              const offset = i * 7, x = states.poses[offset + 3], z = states.poses[offset + 5];
              const cosine = Math.max(-1, Math.min(1, 1 - 2 * (x * x + z * z)));
              largestBody = { id, cells, position: Array.from(states.poses.subarray(offset, offset + 3)),
                tiltDegrees: Math.acos(cosine) * 180 / Math.PI };
            });
            resolve({ report, createdIds: Array.from(changes.bodyIds), removedIds: Array.from(changes.removedIds), largestBody });
          };
          this.addEventListener("message", receive);
          this.postMessage({ type: "advance-step" } satisfies WorkerCommand);
        });
      }
      Reflect.apply(post, this, args);
    };
  });
}

function workPending(report: StepReport) {
  return report.generationPending + report.connectivityPending + report.releaseQueueLength + report.impactPending > 0;
}

const buildings = [...Object.keys(referenceScenes) as ReferenceSceneKind[], "turm"] as const;
for (const building of buildings) {
  test(`Bildfolge ${building}`, async ({ page, browser }, testInfo) => {
    test.setTimeout(120_000);
    await page.bringToFront();
    await page.setViewportSize({ width: 1024, height: 640 });
    await installStepControl(page);
    await recordWorkerReplay(page, true);
    const params = new URLSearchParams({ engineV2: "einsturz", bauwerk: building, measure: "1" });
    const gpu = process.env.HESTIA_V2_GPU;
    if (gpu === "arc" || gpu === "rx") params.set("gpu", gpu);
    if (process.env.HESTIA_V2_SIMD === "0") params.set("simd", "0");
    await page.goto(`/?${params}`);
    await page.waitForFunction(() => !!document.querySelector(".sprengplatz[data-state]"));
    expect(await page.evaluate(() => window.__engineV2?.fatal)).toBeUndefined();
    const reference = building === "turm" ? undefined : referenceScenes[building];
    await expect(page.getByRole("heading")).toHaveText(reference?.name ?? "Turm");
    const adapter = await page.evaluate(() => window.__engineV2?.adapter);
    if (gpu === "rx") {
      await writeFile(testInfo.outputPath("adapter.json"), JSON.stringify(adapter ?? null, null, 2));
      expectRx7900Xtx(adapter);
    }
    const wasm = await page.request.get(`/engine-v2/${params.get("simd") === "0" ? "scalar" : "simd"}/hestia_core_bg.wasm`);
    expect(wasm.ok(), wasm.url()).toBe(true);
    const wasmSha256 = createHash("sha256").update(await wasm.body()).digest("hex");
    const steps: ObservedStep[] = [];
    const frames: { file: string; step: number; completedFrameBeforeCapture: number; sha256: string }[] = [];
    const actions: { group: number | null; step: number }[] = [];
    let triggerStep: number | undefined, movementStep: number | undefined;
    let movingImage = false, tipImage = false, impactImage = false, breakImage = false;
    const tower = building === "turm" || building === "hohlturm";

    async function advance() {
      const observation = await page.evaluate(() => window.__nextStructureStep!());
      steps.push(observation);
      return observation;
    }

    async function capture(stage: string) {
      const step = steps.at(-1)!.report.step;
      const completed = await page.waitForFunction(step => {
        if (window.__engineV2?.fatal) throw new Error(window.__engineV2.fatal);
        return window.__engineV2?.frames.slice(-12).reverse().find(frame => frame.step === step && frame.completedAt !== undefined)?.frame;
      }, step, { timeout: 8000 });
      const file = `${String(frames.length + 1).padStart(2, "0")}-${stage}.png`;
      expect(await page.evaluate(() => document.visibilityState)).toBe("visible");
      const image = await page.screenshot({ path: testInfo.outputPath(file),
        style: ".sprengplatz-controls { visibility: hidden }" });
      frames.push({ file, step, completedFrameBeforeCapture: Number(await completed.jsonValue()),
        sha256: createHash("sha256").update(image).digest("hex") });
    }

    try {
      let current = await advance();
      expect(current.report.initialCells).toBeGreaterThan(0);
      expect(current.report.bodyCells + current.report.particleCells + current.report.directRemovedCellsTotal).toBe(0);
      expect(workPending(current.report)).toBe(false);
      await capture("vorher");
      for (let index = 0; index < (reference?.supportGroups ?? 1); index++) {
        const directBefore = current.report.directRemovedCellsTotal;
        const step = current.report.step + 1;
        actions.push({ group: reference ? index + 1 : null, step });
        if (reference) {
          await page.getByRole("combobox", { name: "Auflager" }).selectOption(String(index));
          await page.getByRole("button", { name: "Auflager entfernen" }).click();
        } else {
          await page.getByRole("button", { name: "Explosion auslösen" }).click();
        }
        let removed = false;
        let quietSteps = 0;
        do {
          current = await advance();
          if (!removed && current.report.directRemovedCellsTotal > directBefore) {
            await capture(reference ? `auflager-${index + 1}` : "eingriff");
            removed = true;
          }
          if (current.report.movingBodies > 0) {
            triggerStep = step;
            movementStep = current.report.step;
            break;
          }
          quietSteps = workPending(current.report) ? 0 : quietSteps + 1;
          expect(current.report.step - step, "Kern verarbeitet den einzelnen Eingriff").toBeLessThan(600);
        } while (workPending(current.report) || (current.report.activeBodies > 0 && quietSteps < 30));
        expect(removed, `Eingriff in Schritt ${step} entfernt Zellen`).toBe(true);
        if (movementStep !== undefined) break;
      }
      expect(movementStep, "Eine Auflageränderung setzt einen Körper in Bewegung").toBeDefined();
      await capture("bewegungsbeginn");
      let quietSteps = 0;
      for (let i = 0; i <= 480; i++) {
        const { report, largestBody } = current;
        if (!movingImage && i >= 8 && report.movingBodies > 0) {
          await capture("bewegung");
          movingImage = true;
        }
        if (tower && !tipImage && largestBody && largestBody.tiltDegrees >= 10) {
          await capture("kippen");
          tipImage = true;
        }
        if (!impactImage && (report.impactPending || report.impactBodyCells || report.impactTerrainCells || report.impactBodyFragments)) {
          await capture("aufprall");
          impactImage = true;
        }
        if (!breakImage && report.impactBodyFragments > 1 && current.removedIds.length && current.createdIds.length > 1) {
          await capture("koerperbruch");
          breakImage = true;
        }
        quietSteps = !workPending(report) && report.movingBodies === 0 ? quietSteps + 1 : 0;
        if (i === 480 || quietSteps >= 30) break;
        current = await advance();
      }
      await page.evaluate(() => window.__replayProbe!.requestCheckpoint());
      await advance();
      await capture("ende");
      if (tower) {
        expect(tipImage, "Der größte verbliebene Turmkörper kippt sichtbar").toBe(true);
        expect(impactImage, "Der Kern meldet einen Aufprall").toBe(true);
      }
      for (const { report } of steps) {
        expect(report.terrainCells + report.bodyCells + report.particleCells + report.directRemovedCellsTotal +
          report.implicitLostCellsTotal + report.unspawnedCells, `Zellbilanz in Schritt ${report.step}`).toBe(report.initialCells);
        expect(report.terrainMassKg + report.bodyMassKg + report.particleMassKg + report.directRemovedMassKg +
          report.implicitLostMassKg + report.unspawnedMassKg, `Massenbilanz in Schritt ${report.step}`).toBe(report.initialMassKg);
      }
      await verifyWorkerReplay(page, testInfo);
    } finally {
      await writeFile(testInfo.outputPath("bildfolge.json"), JSON.stringify({ building, browser: browser.version(),
        adapter, url: page.url(), wasmSha256, actions, triggerStep, movementStep, movingImage, tipImage, impactImage, breakImage, frames, steps }));
      const lastStep = steps.at(-1)?.report.step;
      const commandList = actions.map(({ group, step }) => `${group === null ? "Fußsprengung" : `Auflager ${group}`} in Schritt ${step}`);
      const trigger = actions.find(action => action.step === triggerStep);
      const firstImpact = frames.find(frame => frame.file.endsWith("-aufprall.png"));
      const firstBreak = frames.find(frame => frame.file.endsWith("-koerperbruch.png"));
      const summary = [
        `# ${reference?.name ?? "Massivturm"}`, "",
        `Die Aufzeichnung reicht bis Schritt ${lastStep ?? 0}. Die Folge der Eingriffe war ${commandList.join(", ") || "leer"}.`,
        trigger ? `Die erste Körperbewegung folgt in Schritt ${movementStep} auf ${trigger.group === null ? "die Fußsprengung" : `Auflager ${trigger.group}`} in Schritt ${trigger.step}.`
          : "Der Kern meldete im beobachteten Zeitraum keine Körperbewegung.",
        firstImpact ? `Der Kern meldet Aufprallschaden in Schritt ${firstImpact.step}.` : "Der Kern meldete im beobachteten Zeitraum keinen Aufprallschaden.",
        firstBreak ? `Der Aufprall erzeugt in Schritt ${firstBreak.step} mehrere Körperbruchstücke.`
          : "Der Aufprall erzeugte im beobachteten Zeitraum keine nachgewiesene Übergabe an mehrere Körperbruchstücke.",
        "", "[Schrittberichte, Körperposen und SHA-256 der Bilder](bildfolge.json)", "",
      ];
      for (const frame of frames) {
        summary.push(`![${frame.file} · Schritt ${frame.step}](${frame.file})`, "");
      }
      await writeFile(testInfo.outputPath("bildfolge.md"), summary.join("\n"));
    }
  });
}
