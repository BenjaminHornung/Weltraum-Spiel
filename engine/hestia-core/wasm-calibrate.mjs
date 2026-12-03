import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { setTimeout } from "node:timers/promises";

const [variant, scenario, rawSteps, budgetList = "6", mode] = process.argv.slice(2);
const budgets = budgetList.split(",").map(Number);
const steps = Number(rawSteps);
const population = Number(scenario?.match(/^haufen(200|400|800)$/)?.[1] ?? 200);
const isHaufen = /^haufen(200|400|800)$/.test(scenario);
const repeatCenters = [
  [112, 51, 80], [184, 31, 136], [256, 31, 136], [328, 31, 136],
  [184, 31, 208], [256, 31, 208], [328, 31, 208],
  [184, 31, 280], [256, 31, 280], [328, 31, 280],
];
const repeatInterval = 120;
const editStep = mode === "probe" ? 1 : 61;
const repeatEnd = editStep + (repeatCenters.length - 1) * repeatInterval + 2400;
const terrainIds = { halle: 2, einsturz: 2, turm: 3, haus: 4, "haus-hole": 4, "haus-static": 4, platte: 5 };
const terrain = isHaufen ? 1 : terrainIds[scenario] ?? 0;
assert.ok(variant === "scalar" || variant === "simd", "variant: scalar or simd");
assert.ok(isHaufen || Object.hasOwn(terrainIds, scenario) || ["M", "sphere", "repeat-sphere"].includes(scenario), "case: M, sphere, repeat-sphere, halle, turm, haus, haus-hole, haus-static, platte, haufen200/400/800");
assert.ok(Number.isInteger(steps) && steps >= 61);
assert.ok(budgets.every(budget => Number.isFinite(budget) && budget >= 0.25 && budget <= 12));
assert.ok(mode === undefined || mode === "probe", "mode: probe or omitted for paced run");
assert.ok(scenario !== "repeat-sphere" || steps >= repeatEnd, `repeat-sphere needs at least ${repeatEnd} steps`);

const directory = new URL(`../../apps/weltraum-browser/public/engine-v2/${variant}/`, import.meta.url);
const { default: init, World } = await import(new URL("hestia_core.js", directory));
await init({ module_or_path: await readFile(new URL("hestia_core_bg.wasm", directory)) });
for (const budget of budgets) {
  const world = new World(17845293n, terrain, population);
  world.configure_work(budget, 8, isHaufen ? population : terrain >= 2 ? 240 : 150);
  world.take_changes().free();
  const reports = [];
  const editsAwaitingRelease = [];
  const releaseWaves = [];
  try {
    const start = performance.now();
    let deadline = start;
    for (let step = 1; step <= steps; step++) {
      if (mode !== "probe") {
        const delay = deadline - performance.now();
        if (delay > 0) await setTimeout(delay);
      }
      const beforeStep = performance.now();
      if (step === editStep) {
        if (scenario === "M") world.submit(1, 112, 51, 80);
        if (scenario === "sphere") world.submit_sphere(112, 51, 80, 14, 2);
        if (scenario === "haus-hole") world.submit_house_wall_hole();
        else if (terrain >= 2 && scenario !== "haus-static") world.submit_structure_blast();
        if (!isHaufen && scenario !== "repeat-sphere") editsAwaitingRelease.push(step);
      }
      if (scenario === "repeat-sphere" && step >= editStep && (step - editStep) % repeatInterval === 0) {
        const center = repeatCenters[(step - editStep) / repeatInterval];
        if (center) {
          world.submit_sphere(...center, 14, 2);
          editsAwaitingRelease.push(step);
        }
      }
      const report = JSON.parse(world.step());
      if (!report.generationPending && !report.connectivityPending && !report.releaseQueueLength) {
        releaseWaves.push(...editsAwaitingRelease.splice(0).map(start => step - start + 1));
      }
      reports.push(report);
      world.take_changes().free();
      deadline = Math.max(deadline + 1000 / 60, beforeStep);
    }
    const final = reports.at(-1);
    const elapsedMs = performance.now() - start;
    const summary = {
      variant, scenario, population, budget, stepCount: steps,
      releaseWaveSteps: releaseWaves[0] ?? null, releaseWaves, elapsedMs,
      firstNewBodyStep: reports.find(report => report.newBodies > 0)?.step ?? null,
      generationSteps: reports.filter(report => report.generationPending > 0).length,
      releasePreparedBlocks: reports.reduce((total, report) => total + (report.releasePreparedBlocks ?? 0), 0),
      timeScale: (steps / 60) / (elapsedMs / 1000),
      longestMs: Math.max(...reports.map(report => report.totalMs)),
      stepsAbove25Ms: reports.filter(report => report.totalMs > 25).length,
      slowestSteps: reports.toSorted((a, b) => b.totalMs - a.totalMs).slice(0, 4)
        .map(({ step, totalMs, physicsMs, physicsSubsteps, applyMs, connectivityMs, stabilityMs,
          releaseMs, releaseColliderMs, returnMs, returnColliderMs, impactBodyPlanningMs,
          impactBodyTransferMs, workUnits, activeBodies }) => ({
          step, totalMs, physicsMs, physicsSubsteps, applyMs, connectivityMs, stabilityMs,
          releaseMs, releaseColliderMs, returnMs, returnColliderMs, impactBodyPlanningMs,
          impactBodyTransferMs, workUnits, activeBodies,
        })),
      restQuietWindowEndStep: final.restQuietWindowEndStep, restSettledStep: final.restSettledStep,
      restStableSteps: final.restStableSteps, retirementWakeWaves: final.retirementWakeWaves,
      restRetainedLargeBodies: final.restRetainedLargeBodies,
      restRetainedGeometryBodies: final.restRetainedGeometryBodies,
      maxTerrainPenetrationM: Math.max(...reports.map(report => report.maxTerrainPenetrationM)),
      movingPeak: Math.max(...reports.map(report => report.movingBodies)),
      activePeak: Math.max(...reports.map(report => report.activeBodies)),
      peakBodyCount: Math.max(...reports.map(report => report.bodyCount)), bodyCount: final.bodyCount,
      releaseQueueLength: final.releaseQueueLength, oldestQueuedWaitSteps: final.oldestQueuedWaitSteps,
      releaseWaitMaxSteps: final.releaseWaitMaxSteps, returnStats: final.returnStats,
      stateHash: world.state_hash(),
      fragmentCellsTotal: final.fragmentCellsTotal, fragmentParticleCellsTotal: final.fragmentParticleCellsTotal,
      stabilityReleasedCells: reports.reduce((total, report) => total + report.stabilityReleasedCells, 0),
      overloadParticleFragments: reports.reduce((total, report) => total + report.overloadParticleFragments, 0),
      overloadParticleSteps: reports.filter(report => report.overloadParticleFragments > 0).length,
      escapedDebrisBodies: reports.reduce((total, report) => total + report.escapedDebrisBodies, 0),
      escapedDebrisCells: reports.reduce((total, report) => total + report.escapedDebrisCells, 0),
      directRemovedCellsTotal: final.directRemovedCellsTotal,
      implicitLostCellsTotal: final.implicitLostCellsTotal,
      impactBodyFragments: reports.reduce((total, report) => total + report.impactBodyFragments, 0),
      impactBodyCells: reports.reduce((total, report) => total + report.impactBodyCells, 0),
      impactTerrainCells: reports.reduce((total, report) => total + report.impactTerrainCells, 0),
      balanceErrorSteps: reports.filter(report =>
        report.initialCells !== report.terrainCells + report.looseCells + report.bodyCells + report.particleCells +
          report.directRemovedCellsTotal + report.implicitLostCellsTotal + report.unspawnedCells ||
        report.initialMassKg !== report.terrainMassKg + report.looseMassKg + report.bodyMassKg + report.particleMassKg +
          report.directRemovedMassKg + report.implicitLostMassKg + report.unspawnedMassKg).length,
      spawned: final.spawnedHaufenBodies, heightM: final.haufenHeightM,
      overWall: final.escapedOverWall, throughWall: final.escapedThroughWall, throughFloor: final.escapedThroughFloor,
    };
    if (scenario === "repeat-sphere") summary.retirementDiagnostics = JSON.parse(world.retirement_diagnostics());
    if (mode !== "probe") summary.stepTimes = reports;
    console.log(JSON.stringify(summary));
  } finally {
    world.free();
  }
}
