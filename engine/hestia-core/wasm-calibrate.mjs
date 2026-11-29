import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { setTimeout } from "node:timers/promises";

const [variant, scenario, rawSteps, budgetList = "6", mode] = process.argv.slice(2);
const budgets = budgetList.split(",").map(Number);
const steps = Number(rawSteps);
const population = Number(scenario?.match(/^haufen(200|400|800)$/)?.[1] ?? 200);
const isHaufen = /^haufen(200|400|800)$/.test(scenario);
const repeatCenters = [
  [112, 31, 80], [184, 11, 136], [256, 11, 136], [328, 11, 136],
  [184, 11, 208], [256, 11, 208], [328, 11, 208],
  [184, 11, 280], [256, 11, 280], [328, 11, 280],
];
const repeatInterval = 120;
const editStep = mode === "probe" ? 1 : 61;
const repeatEnd = editStep + (repeatCenters.length - 1) * repeatInterval + 2400;
const terrain = isHaufen ? 1 : scenario === "einsturz" ? 2 : 0;
assert.ok(variant === "scalar" || variant === "simd", "variant: scalar or simd");
assert.ok(isHaufen || ["einsturz", "M", "sphere", "repeat-sphere"].includes(scenario), "case: M, sphere, repeat-sphere, einsturz, haufen200/400/800");
assert.ok(Number.isInteger(steps) && steps >= 61);
assert.ok(budgets.every(budget => Number.isFinite(budget) && budget >= 0.25 && budget <= 12));
assert.ok(mode === undefined || mode === "probe", "mode: probe or omitted for paced run");
assert.ok(scenario !== "repeat-sphere" || steps >= repeatEnd, `repeat-sphere needs at least ${repeatEnd} steps`);

const directory = new URL(`../../apps/weltraum-browser/public/engine-v2/${variant}/`, import.meta.url);
const { default: init, World } = await import(new URL("hestia_core.js", directory));
await init({ module_or_path: await readFile(new URL("hestia_core_bg.wasm", directory)) });
for (const budget of budgets) {
  const world = new World(17845293n, terrain, population);
  world.configure_work(budget, 8, isHaufen ? population : terrain === 2 ? 240 : 96);
  world.take_changes().free();
  const reports = [];
  let releaseWaveSteps = null;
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
        if (scenario === "M") world.submit(1, 112, 31, 80);
        if (scenario === "sphere") world.submit_sphere(112, 31, 80, 14, 2);
        if (scenario === "einsturz") world.submit_remove_supports();
      }
      if (scenario === "repeat-sphere" && step >= editStep && (step - editStep) % repeatInterval === 0) {
        const center = repeatCenters[(step - editStep) / repeatInterval];
        if (center) world.submit_sphere(...center, 14, 2);
      }
      const report = JSON.parse(world.step());
      if (!isHaufen && step >= editStep && releaseWaveSteps === null &&
          !report.generationPending && !report.connectivityPending && !report.releaseQueueLength) {
        releaseWaveSteps = step - editStep + 1;
      }
      reports.push(report);
      world.take_changes().free();
      deadline = Math.max(deadline + 1000 / 60, beforeStep);
    }
    const final = reports.at(-1);
    const elapsedMs = performance.now() - start;
    const summary = {
      variant, scenario, population, budget, stepCount: steps, releaseWaveSteps, elapsedMs,
      timeScale: (steps / 60) / (elapsedMs / 1000),
      longestMs: Math.max(...reports.map(report => report.totalMs)),
      movingPeak: Math.max(...reports.map(report => report.movingBodies)),
      activePeak: Math.max(...reports.map(report => report.activeBodies)),
      peakBodyCount: Math.max(...reports.map(report => report.bodyCount)), bodyCount: final.bodyCount,
      releaseQueueLength: final.releaseQueueLength, oldestQueuedWaitSteps: final.oldestQueuedWaitSteps,
      releaseWaitMaxSteps: final.releaseWaitMaxSteps, returnStats: final.returnStats,
      overloadParticleFragments: reports.reduce((total, report) => total + report.overloadParticleFragments, 0),
      overloadParticleSteps: reports.filter(report => report.overloadParticleFragments > 0).length,
      escapedDebrisBodies: reports.reduce((total, report) => total + report.escapedDebrisBodies, 0),
      escapedDebrisCells: reports.reduce((total, report) => total + report.escapedDebrisCells, 0),
      directRemovedCellsTotal: final.directRemovedCellsTotal,
      balanceErrorSteps: reports.filter(report =>
        report.initialCells !== report.terrainCells + report.bodyCells + report.particleCells +
          report.directRemovedCellsTotal + report.unspawnedCells ||
        report.initialMassKg !== report.terrainMassKg + report.bodyMassKg + report.particleMassKg +
          report.directRemovedMassKg + report.unspawnedMassKg).length,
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
