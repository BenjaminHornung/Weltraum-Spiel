import assert from "node:assert/strict";
import test from "node:test";
import { auditMaterials, isSchuttQuiet, timingSummary } from "./schutt-audit.mjs";

const stock = (cells, massKg) => ({ cells, massKg });
const zero = stock(0, 0);
const scene = (materialId, initial, loose) => ({
  materialId, initial, loose, fixed: zero, bodies: zero, flight: zero,
  directRemoved: zero, unspawned: zero, implicitLost: zero,
});
const row = {
  step: 10, initialCells: 2, initialMassKg: 4, looseCells: 2, looseMassKg: 4,
  terrainCells: 0, terrainMassKg: 0, bodyCells: 0, bodyMassKg: 0, particleCells: 0, particleMassKg: 0,
  directRemovedCellsTotal: 0, directRemovedMassKg: 0, unspawnedCells: 0, unspawnedMassKg: 0,
  implicitLostCellsTotal: 0, implicitLostMassKg: 0,
  materialBalance: Array.from({ length: 15 }, (_, id) => scene(id, zero, zero)),
};
row.materialBalance[1] = scene(1, stock(1, 1), stock(1, 1));
row.materialBalance[2] = scene(2, stock(1, 3), stock(1, 3));

test("A requires each material's conservation even when aggregate mass and cells close", () => {
  assert.deepEqual(auditMaterials(row), []);
  const swapped = structuredClone(row);
  swapped.materialBalance[1].loose = stock(1, 3);
  swapped.materialBalance[2].loose = stock(1, 1);
  assert.equal(auditMaterials(swapped).length, 2);
  const duplicates = structuredClone(row);
  duplicates.materialBalance[4].materialId = 3;
  assert.ok(auditMaterials(duplicates).length > 0);
  assert.ok(auditMaterials({ ...row, materialBalance: undefined }).length > 0);
});

test("K quiet requires a drained world, including pending work from sleeping bodies", () => {
  const drained = {
    particleCells: 0, flightPackets: 0, looseActiveCells: 0, activeBodies: 0,
    releaseQueueLength: 0, pendingImpactCells: 0, impactPending: 0, detachedWaitingCells: 0,
    generationPending: 0, connectivityPending: 0, fracturePlansPending: 0, editsWaiting: 0, editsInProgress: 0,
    returnWorkUnits: 0, returnCommitDemandUnits: 0, returnBudgetBlockedBodies: 0,
  };
  assert.equal(isSchuttQuiet(drained), true);
  for (const field of Object.keys(drained)) {
    assert.equal(isSchuttQuiet({ ...drained, [field]: 1 }), false, field);
    assert.equal(isSchuttQuiet({ ...drained, [field]: undefined }), false, field);
  }
});

test("K uses core-own residual p99.9, absolute max and actual frame intervals", () => {
  const steps = Array.from({ length: 1000 }, (_, i) => ({ step: i + 1, totalMs: 8, physicsMs: 1 }));
  steps[555] = { step: 556, totalMs: 13, physicsMs: 0 };
  const frames = Array.from({ length: 21 }, (_, frame) => ({ cpuIntervalMs: frame === 0 ? null : frame === 20 ? 40 : 16 }));
  const { ownP999Ms, ownMaxMs, frameP95Ms, frameMaxMs, worstSecondMeanMs } = timingSummary(steps, frames);
  assert.equal(ownP999Ms, 7);
  assert.equal(ownMaxMs, 13);
  assert.equal(frameP95Ms, 16);
  assert.equal(frameMaxMs, 40);
  assert.ok(Math.abs(worstSecondMeanMs - 485 / 60) < 1e-10);
});

test("K keeps projection out of the core time gates and ranks both measured peaks", () => {
  const rows = [
    { step: 1, totalMs: 6, physicsMs: 2, displayProjectionMs: 4 },
    { step: 2, totalMs: 9, physicsMs: 3, displayProjectionMs: 2 },
    { step: 3, totalMs: 3, physicsMs: 1 },
  ];
  const result = timingSummary(rows, []);
  assert.equal(result.totalMaxMs, 9);
  assert.equal(result.projectionSamples, 2);
  assert.equal(result.largestProjections[0].step, 1);
  assert.equal(result.largestCoreAndProjection[0].step, 2);
  assert.equal(result.largestCoreAndProjection[0].coreAndProjectionMs, 11);
});
