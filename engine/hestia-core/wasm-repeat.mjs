import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const [variant, ...selected] = process.argv.slice(2);
assert.ok(["scalar", "simd"].includes(variant), "choose scalar or simd");
const buildingIds = { halle: 2, turm: 3, haus: 4 };
const centers = [
  [112, 51, 80], [184, 31, 136], [256, 31, 136], [328, 31, 136],
  [184, 31, 208], [256, 31, 208], [328, 31, 208],
  [184, 31, 280], [256, 31, 280], [328, 31, 280],
];
const directory = new URL(`../../apps/weltraum-browser/public/engine-v2/${variant}/`, import.meta.url);
const { default: init, World } = await import(new URL("hestia_core.js", directory));
await init({ module_or_path: await readFile(new URL("hestia_core_bg.wasm", directory)) });

function run(scenario) {
  const spheres = scenario === "repeat-sphere";
  assert.ok(spheres || Object.hasOwn(buildingIds, scenario), `unknown scenario ${scenario}`);
  const world = new World(17845293n, buildingIds[scenario] ?? 0);
  try {
    world.take_changes().free();
    const reports = [];
    let longestStep;
    let above25 = 0;
    const steps = spheres ? 3481 : scenario === "haus" ? 3600 : 1320;
    for (let step = 0; step < steps; step++) {
      if (spheres && step % 120 === 0 && centers[step / 120]) {
        world.submit_sphere(...centers[step / 120], 14, 2);
      } else if (!spheres && step === 0) {
        world.submit_structure_blast();
      }
      const report = JSON.parse(world.step());
      if (!longestStep || report.totalMs > longestStep.totalMs) {
        longestStep = report;
      }
      above25 += Number(report.totalMs > 25);
      assert.ok(report.maxTerrainPenetrationM <= 0.25,
        `${scenario} penetrated ${report.maxTerrainPenetrationM} m in step ${report.step}`);
      assert.equal(report.terrainCells + report.bodyCells + report.particleCells + report.directRemovedCellsTotal,
        report.initialCells, `${scenario} cell balance at step ${step}`);
      assert.equal(report.terrainMassKg + report.bodyMassKg + report.particleMassKg + report.directRemovedMassKg,
        report.initialMassKg, `${scenario} mass balance at step ${step}`);
      reports.push(Object.fromEntries(Object.entries(report).filter(([name]) => !name.endsWith("Ms"))));
      world.take_changes().free();
    }
    return { stateHash: world.state_hash(), reports, longestStep, above25 };
  } finally {
    world.free();
  }
}

for (const scenario of selected.length ? selected : [...Object.keys(buildingIds), "repeat-sphere"]) {
  const first = run(scenario);
  const second = run(scenario);
  for (let i = 0; i < first.reports.length; i++) {
    assert.deepEqual(first.reports[i], second.reports[i], `${scenario} differs at step ${i + 1}`);
  }
  assert.equal(first.stateHash, second.stateHash, `${scenario} end state differs`);
  const last = first.reports.at(-1);
  const sum = name => first.reports.reduce((total, report) => total + report[name], 0);
  const tail = first.reports.slice(-60);
  console.log(JSON.stringify({
    variant, scenario, identicalRuns: 2, stateHash: first.stateHash,
    bodyCount: last.bodyCount, bodiesCreated: sum("newBodies"), impactFragments: sum("impactBodyFragments"),
    particleGroups: sum("particles"), returnedBodies: sum("returnedBodies"),
    fragmentCells: last.fragmentCellsTotal, fragmentParticleCells: last.fragmentParticleCellsTotal,
    pendingFragments: last.releaseQueueLength,
    pendingChanges: last.generationPending + last.connectivityPending + last.impactPending,
    maxTerrainPenetrationM: Math.max(...first.reports.map(report => report.maxTerrainPenetrationM)),
    maxPhysicsSubsteps: Math.max(...first.reports.map(report => report.physicsSubsteps)),
    lastPoseChangeStep: first.reports.findLast(report => report.maxPoseDeltaMmPerSecond > 1)?.step ?? 0,
    restQuietWindowEndStep: last.restQuietWindowEndStep,
    restSettledStep: last.restSettledStep,
    restStableSteps: last.restStableSteps,
    retirementWakeWaves: last.retirementWakeWaves,
    restRetainedLargeBodies: last.restRetainedLargeBodies,
    restRetainedGeometryBodies: last.restRetainedGeometryBodies,
    longestStepMs: first.longestStep.totalMs, stepsAbove25Ms: first.above25,
    longestStepPhysicsMs: first.longestStep.physicsMs,
    releaseWaitMaxSteps: last.releaseWaitMaxSteps,
    finalSecondPoseDeltaMmPerSecond: Math.max(...tail.map(report => report.maxPoseDeltaMmPerSecond)),
    finalSecondQuietAwake: Math.max(...tail.map(report => report.quietAwakeBodies)),
    finalSecondBlockChanges: tail.reduce((total, report) => total + report.changedTerrainBlocks, 0),
  }));
}
