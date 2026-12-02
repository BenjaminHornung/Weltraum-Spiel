import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [recording, assets] = process.argv.slice(2);
const { fixedReplay: replay } = JSON.parse(await readFile(recording));
assert.equal(replay.terrain, "halle");
assert.equal(replay.threads, 0);
assert.equal(replay.simd, true);
assert.equal(replay.endStep, 1800);
assert.equal(replay.commands.length, 120);
const directory = resolve(assets, "engine-v2/simd");
const bytes = await readFile(resolve(directory, "hestia_core_bg.wasm"));
const wasmSha256 = createHash("sha256").update(bytes).digest("hex");
const { default: init, World } = await import(pathToFileURL(resolve(directory, "hestia_core.js")).href);
await init({ module_or_path: bytes });
const world = new World(BigInt(replay.seed), replay.terrainId, replay.haufenCount);
const { workBudgetMs, particleThreshold, activeLimit } = replay.workLimits;
world.configure_work(workBudgetMs, particleThreshold, activeLimit);
assert.deepEqual(JSON.parse(world.work_limits()), replay.workLimits);
world.take_changes().free();
let command = 0, roofParticles = 0, overloadCells = 0, returnedCells = 0, returnCount = 0;
let maxAge = 0, maxPlanAge = 0, firstReturn, lastReturn, end;
const recent = [];
const returnedAt = {};
let peakEight = { cells: 0 };
try {
  for (let step = 1; step <= replay.endStep; step++) {
    while (replay.commands[command]?.step === step) {
      const offer = replay.commands[command++];
      assert.equal(offer.kind, "sphere");
      world.submit_sphere(...offer.cell, offer.radius, offer.impulse);
    }
    const report = JSON.parse(world.step());
    const changes = world.take_changes();
    const counts = changes.particle_cell_counts(), materials = changes.particle_material_ids();
    let roof = 0;
    for (let i = 0; i < counts.length; i++) {
      if (materials[i] === 5) roof += counts[i];
    }
    changes.free();
    assert.equal(report.step, step);
    assert.ok(report.workUnits <= report.workAvailableUnits);
    assert.equal(report.initialCells, report.terrainCells + report.bodyCells + report.particleCells +
      report.directRemovedCellsTotal + report.implicitLostCellsTotal + report.unspawnedCells);
    assert.equal(report.initialMassKg, report.terrainMassKg + report.bodyMassKg + report.particleMassKg +
      report.directRemovedMassKg + report.implicitLostMassKg + report.unspawnedMassKg);
    roofParticles += roof;
    overloadCells += report.overloadParticleCells;
    maxAge = Math.max(maxAge, report.oldestDetachedWaitSteps, report.releaseWaitMaxSteps);
    maxPlanAge = Math.max(maxPlanAge, report.oldestPlanWaitSteps, report.completedPlanAgeSteps);
    if (report.returnTransfers.length) {
      firstReturn ??= step;
      lastReturn = step;
      returnCount += report.returnTransfers.length;
      returnedCells += report.returnTransfers.reduce((sum, transfer) => sum + transfer.terrainCells, 0);
      for (const threshold of [100, 1000, 4000, 10000, 20000, 30000]) {
        if (returnedCells >= threshold) returnedAt[threshold] ??= step;
      }
    }
    recent.push({ roof, overload: report.overloadParticleCells, direct: report.removedCells });
    if (recent.length > 8) recent.shift();
    const cells = recent.reduce((sum, item) => sum + item.roof, 0);
    if (recent.length === 8 && cells > peakEight.cells) {
      peakEight = { start: step - 7, end: step, cells,
        overload: recent.reduce((sum, item) => sum + item.overload, 0),
        direct: recent.reduce((sum, item) => sum + item.direct, 0) };
    }
    end = { step, terrain: report.terrainCells, body: report.bodyCells, particle: report.particleCells,
      direct: report.directRemovedCellsTotal, loss: report.implicitLostCellsTotal,
      queuedParts: report.detachedWaitingParts, queuedCells: report.detachedWaitingCells };
  }
  assert.equal(command, replay.commands.length);
  const stateHash = world.state_hash();
  if (wasmSha256 === replay.wasmSha256) assert.equal(stateHash, replay.stateHash);
  console.log(JSON.stringify({ wasmSha256, stateHash, originalHash: replay.stateHash, roofParticles,
    overloadCells, peakEight, returnedCells, returnedAt, returnCount, firstReturn, lastReturn, maxAge, maxPlanAge, end }, null, 2));
} finally {
  world.free();
}
