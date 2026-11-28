import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

const [file, target = "target-phase-b"] = process.argv.slice(2);
assert(/^[\w-]+\.json$/.test(file));
assert(/^target(?:-[\w-]+)?$/.test(target));
const read = path => readFileSync(new URL(path, import.meta.url));
const raw = JSON.parse(read(file));
const sha = path => createHash("sha256").update(read(path)).digest("hex");
const executable = sha(`${target}/release/hestia-v2-kern.exe`);
const wasm = sha(`${target}/wasm32-unknown-unknown/release/web/kern_bg.wasm`);
assert.equal(raw.nativeSha256, executable);
assert.equal(raw.error, undefined);
assert.equal(raw.runs.length, raw.phase === "A" ? 4 : raw.headed ? 3 : 60);
const groups = new Map();
let inventory;
let totalSteps = 0;

function budget(steps) {
  let worst = { meanMs: -Infinity };
  for (let first = 0; first + 60 <= steps.length; first++) {
    const window = steps.slice(first, first + 60);
    const meanMs = window.reduce((sum, step) => sum + step.totalMs, 0) / 60;
    if (meanMs > worst.meanMs) {
      worst = { meanMs, over: window.filter(step => step.totalMs > 16.7).length };
    }
  }
  return worst;
}

for (const run of raw.runs) {
  const { result, scene } = run;
  const { stepTimes, outcome } = result;
  totalSteps += stepTimes.length;
  assert.equal(run.exitCode, 0);
  assert.equal(run.processGuard, "no competing spike process");
  assert(run.host.some(item => item.position === "during"));
  assert(run.host.some(item => item.position === "before"));
  assert(run.host.some(item => item.position === "after"));
  if (run.runtime === "browser") {
    assert.equal(result.wasmSha256, wasm);
    assert.equal(result.worker, "DedicatedWorkerGlobalScope");
    assert.equal(result.crossOriginIsolated, true);
    assert.equal(result.headless, !raw.headed);
  }
  assert.equal(outcome.massFailures, 0);
  assert.equal(outcome.nonFinite, 0);
  if (scene === "Pile") {
    assert.equal(outcome.bodies, 200);
    assert.equal(outcome.pileSource.accepted, 200);
    assert.equal(outcome.initialFalling.nonCuboids, 200);
    assert(outcome.initialFalling.sizes.every(size => size >= 50 && size <= 500));
    inventory ??= outcome.initialFalling.sizes;
    assert.deepEqual(outcome.initialFalling.sizes, inventory);
    const drop = outcome.dropEvidence;
    assert.equal(drop.initialOverlaps, 0);
    assert.equal(drop.inserted.length, 200);
    assert.equal(drop.inserted.at(-1).step, 49);
    assert(drop.projectedOverlaps > 0);
    assert(drop.inserted.every(item => item.eulerRadians.every(angle => angle !== 0)));
    assert(stepTimes.length <= 1800);
  } else {
    assert(stepTimes.length >= 361);
    assert.equal(result.preludeSteps, 60);
    assert.equal(stepTimes.filter(step => step.phase === "prelude").length, 60);
    assert.equal(stepTimes[60].phase, "edit");
    if (scene === "M") {
      assert.equal(outcome.edit.removed, 5000);
      assert.equal(outcome.edit.releasedFaces, 8749);
      assert.equal(outcome.edit.fragments.nonCuboids, 52);
      assert.equal(outcome.bodies, 77);
    }
  }
  if (result.stopReason === "restConfirmed") assert(stepTimes.at(-1).quietSteps >= 30);
  const worst = budget(stepTimes);
  const near = (a, b) => assert(Math.abs(a - b) < 1e-6);
  near(worst.meanMs, run.budget.worstRolling60.meanMs);
  near(Math.max(...stepTimes.map(step => step.totalMs)), run.budget.maxMs);
  for (const step of stepTimes) {
    near(step.totalMs, step.generateMs + step.applyMs + step.connectivityMs + step.formationMs +
      step.rapierTransferMs + step.physicsMs);
  }
  const key = [run.runtime, run.scene, run.variant].join("/");
  if (!groups.has(key)) groups.set(key, []);
  const rows = groups.get(key);
  assert(!rows.some(row => row.repeat === run.repeat));
  rows.push(run);
}

const mib = bytes => Number.isFinite(bytes) ? bytes / 1048576 : null;
const max = values => values.length ? Math.max(...values) : null;
const spread = values => {
  const sorted = values.filter(Number.isFinite).sort((a, b) => a - b);
  if (!sorted.length) return null;
  return [sorted[0], sorted[Math.floor(sorted.length / 2)], sorted.at(-1)];
};
const summaries = [];
for (const [key, runs] of groups) {
  assert.equal(runs.length, raw.repeats);
  const aggregate = get => spread(runs.map(get));
  summaries.push({
    key,
    worstMeanMs: aggregate(r => r.budget.worstRolling60.meanMs),
    overInWorst: aggregate(r => r.budget.worstRolling60.stepsOver16_7Ms),
    maxStepMs: aggregate(r => r.budget.maxMs),
    overInRun: aggregate(r => r.budget.allStepsOver16_7Ms),
    p50Ms: aggregate(r => r.budget.p50Ms),
    p95Ms: aggregate(r => r.budget.p95Ms),
    simSeconds: aggregate(r => r.result.simulatedSeconds),
    rested: runs.filter(r => r.result.stopReason === "restConfirmed").length,
    movingPeak: aggregate(r => r.result.outcome.peakMovingBodies),
    movingSeries: [0.5, 1, 2, 4, 8, 16, 30].map(seconds =>
      aggregate(r => r.result.stepTimes[Math.round(seconds * 60) - 1]?.movingBodies)),
    sleeping: aggregate(r => r.result.outcome.sleeping),
    movingAtEnd: aggregate(r => r.result.outcome.aboveRestThreshold),
    belowAtEnd: aggregate(r => r.result.outcome.belowFloor),
    outsideAtEnd: aggregate(r => r.result.outcome.outside),
    outsideEver: aggregate(r => r.result.outcome.dropEvidence?.outsideEver.length),
    belowEver: aggregate(r => r.result.outcome.dropEvidence?.belowFloorEver.length),
    projectedOverlaps: aggregate(r => r.result.outcome.dropEvidence?.projectedOverlaps),
    heightMeters: aggregate(r => r.result.outcome.pileSupport?.heightMeters),
    fragmentPairs: aggregate(r => r.result.outcome.dynamicContactPairs),
    supportedBodies: aggregate(r => r.result.outcome.pileSupport?.restingOnFragmentsOnly),
    supportDepth: aggregate(r => r.result.outcome.pileSupport?.longestSupportChain),
    nativeMiB: aggregate(r => r.runtime === "native" ?
      mib(max(r.host.map(item => item.runWorkingSetBytes).filter(Number.isFinite))) : null),
    wasmMiB: aggregate(r => r.result.wasmMemory ? mib(max(r.result.wasmMemory.map(item => item.bytes))) : null),
    chromiumMiB: aggregate(r => r.runtime === "browser" ?
      mib(max(r.host.flatMap(item => item.browserProcesses.length ?
        [item.browserProcesses.reduce((sum, process) => sum + process.workingSetBytes, 0)] : []))) : null),
    edit: runs[0].scene === "Pile" ? null : Object.fromEntries(
      ["generateMs", "applyMs", "connectivityMs", "formationMs", "rapierTransferMs", "physicsMs", "totalMs"]
        .map(field => [field, aggregate(r => r.result.stepTimes[60][field])])),
    editContacts: runs[0].scene === "M" ? Object.fromEntries(
      ["newPairs", "activePairs", "contactManifolds", "contactPoints", "solverMs", "narrowPhaseMs"]
        .map(field => [field, aggregate(r => r.result.stepTimes[60].rapier[field])])) : null,
  });
}
console.log(JSON.stringify({
  checkedRuns: raw.runs.length, totalSteps, executable, wasm, commit: raw.commit, cpu: raw.cpu,
  chromium: [...new Set(raw.runs.map(r => r.result.chromium).filter(Boolean))],
  power: [...new Set(raw.runs.flatMap(r => [r.powerBefore.line, r.powerAfter.line]))],
  source: raw.runs.find(r => r.scene === "Pile")?.result.outcome.pileSource,
  inventory,
  summaries,
}));
