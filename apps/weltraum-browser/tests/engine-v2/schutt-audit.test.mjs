import assert from "node:assert/strict";
import test from "node:test";
import { auditMaterials, auditProgress, auditSchuttStep, isSchuttQuiet, timingSummary } from "./schutt-audit.mjs";
import { probeTrace } from "./schutt-probe-jobs.mjs";

test("J compares work and material independently of measured phase times", () => {
  const trace = (looseMs, looseWorkUnits) => probeTrace({ cases: [{
    name: "F", hash: "abcd", probe: { steps: [{ phaseTimings: { loose: looseMs }, looseWorkUnits }] },
  }] });
  assert.equal(trace(2, 400), trace(3, 400));
  assert.notEqual(trace(2, 400), trace(2, 401));
});

const stock = (cells, massKg) => ({ cells, massKg });

test("M counts lost work across steps, including preparations started before the reset", () => {
  const phaseTimings = { scheduling: 0, loose: 3, edits: 0, escaped: 0, impact: 0,
    retirement: 2, damage: 0, release: 0, physics: 1, restAndReport: 0, displayChanges: 0 };
  const first = { workUnits: 499, maxSleepingBodyAgeSteps: 299, totalMs: 6.25, phaseTimings, emergencyDeposits: [],
    retirementDiscardsByReason: { terrain: 0, rubble: 0, landingSurface: 0, neighborMovedOrWoken: 0, other: 0 },
    looseColliderTileChanges: 4, looseSleepingBodiesWoken: 2, looseAwakeSleepTimersReset: 1, implicitLosses: [],
    depositSearchesStarted: 1, depositSearchesDiscarded: 0, depositDiscardedWorkUnits: 0,
    retirementPreparationsStarted: 1, retirementPreparationsDiscarded: 0, retirementDiscardedWorkUnits: 0 };
  const second = { ...first, workUnits: 1, maxSleepingBodyAgeSteps: 300, depositSearchesStarted: 0,
    retirementDiscardsByReason: { ...first.retirementDiscardsByReason, rubble: 1 },
    retirementPreparationsStarted: 0, retirementPreparationsDiscarded: 1, retirementDiscardedWorkUnits: 50 };
  const sums = auditProgress([first, second]);
  assert.equal(sums.discardedShare, .1);
  assert.equal(sums.sleepAge, 300);
  assert.equal(sums.retirementDiscardsByReason.rubble, 1);
  assert.equal(sums.looseColliderTileChanges, 8);
  assert.equal(auditProgress([{ ...second, retirementDiscardsByReason: first.retirementDiscardsByReason }]), null);
  assert.equal(sums.residualP999Ms, .25);
  assert.equal(auditProgress([{ ...first, totalMs: null }]), null);
  assert.equal(auditProgress([{ ...first, phaseTimings: { ...phaseTimings, loose: undefined } }]), null);
});

test("N10 distinguishes a lateral escape from a breach of the original floor", () => {
  const report = { looseCells: 0, looseActiveCells: 0, flightPackets: 0, particleCells: 0,
    depositedCellsTotal: 0, looseWorkUnits: 0, workUnits: 0, workAvailableUnits: 6000, oldestPacketWaitSteps: 0,
    workByKind: { loose: { units: 0, ms: 0 } }, implicitLosses: [{ reason: "outsideWorldSide", cellCount: 1 }] };
  assert.deepEqual(auditSchuttStep(report), []);
  report.implicitLosses[0].reason = "belowFloor";
  assert.equal(auditSchuttStep(report).length, 1);
  assert.deepEqual(auditSchuttStep(report, true), []);
  assert.deepEqual(auditSchuttStep({ ...report, workUnits: 3001, workAvailableUnits: 3000 }, true),
    ["world exceeded its available work budget"]);
});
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
  const loss = structuredClone(row);
  loss.materialBalance[1].loose = zero;
  loss.materialBalance[1].implicitLost = stock(1, 1);
  Object.assign(loss, { looseCells: 1, looseMassKg: 3, implicitLostCellsTotal: 1, implicitLostMassKg: 1,
    implicitLosses: [{ materialId: 1, cellCount: 1, massKg: 1 }] });
  assert.deepEqual(auditMaterials(loss, row.materialBalance, row.materialBalance), []);
  loss.implicitLosses[0].materialId = 2;
  assert.equal(auditMaterials(loss, row.materialBalance, row.materialBalance).length, 2);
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
