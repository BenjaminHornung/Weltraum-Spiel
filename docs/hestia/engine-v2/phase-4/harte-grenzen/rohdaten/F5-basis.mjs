import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";

const commit = "a78e2053ccf6b9c4acc5b7eacf1d9f04b0f24ccf";
const cwd = new URL("../../../../../../", import.meta.url);
const core = "apps/weltraum-browser/public/engine-v2/scalar/";
const scene = "apps/weltraum-browser/src/engine-v2/city/city-block.bin";
const browserRecord = "docs/hestia/engine-v2/integration-2/rohdaten/stadt/F5/scalar-0t-1.json";
const command = "node docs/hestia/engine-v2/phase-4/harte-grenzen/rohdaten/F5-basis.mjs";
const gitShow = path => execFileSync("git", ["show", `${commit}:${path}`], { cwd, maxBuffer: 8 * 1024 * 1024 });
const sha256 = bytes => createHash("sha256").update(bytes).digest("hex");

const glue = gitShow(`${core}hestia_core.js`);
const wasm = gitShow(`${core}hestia_core_bg.wasm`);
const city = gitShow(scene);
const { recording } = JSON.parse(gitShow(browserRecord));
const wasmSha256 = sha256(wasm);
assert.equal(wasmSha256, recording.wasmSha256);
assert.equal(recording.simd, false);
assert.equal(recording.threads, 0);

const { initSync, World } = await import(`data:text/javascript;base64,${glue.toString("base64")}`);
initSync({ module: wasm });
const world = World.voxel_scene(BigInt(recording.seed), city);
const rows = [];
const timerSamples = [];
const sampleSteps = [840, 870, 890, 895, 896, 897, 898, 899, 900];

try {
  const { workBudgetMs, particleThreshold, activeLimit } = recording.workLimits;
  world.configure_work(workBudgetMs, particleThreshold, activeLimit);
  world.take_changes().free();
  for (let step = 1; step <= recording.endStep; step++) {
    for (const edit of recording.commands) {
      if (edit.step !== step) continue;
      assert.equal(edit.kind, "sphere");
      world.submit_sphere(...edit.cell, edit.radius, edit.impulse);
    }
    const report = JSON.parse(world.step());
    assert.equal(report.step, step);
    world.take_changes().free();
    if (step > recording.endStep - 60) {
      const { bodyCount, activeBodies, quietAwakeBodies, movingBodies,
        contactPairs, awakeContactPairs, awakeContactPoints, maxPoseDeltaMmPerSecond,
        restQuietWindowEndStep, restSettledStep, restStableSteps,
        generationPending, connectivityPending, releaseQueueLength, impactPending } = report;
      rows.push({ step, bodyCount, activeBodies, quietAwakeBodies, movingBodies,
        contactPairs, awakeContactPairs, awakeContactPoints, maxPoseDeltaMmPerSecond,
        restQuietWindowEndStep, restSettledStep, restStableSteps,
        generationPending, connectivityPending, releaseQueueLength, impactPending });
    }
    if (sampleSteps.includes(step) && step < recording.endStep) {
      const bodies = JSON.parse(world.retirement_diagnostics());
      const below125ms = bodies.filter(body => !body.sleeping && body.eligibleSeconds < 0.125);
      timerSamples.push({ step, below125ms });
    }
  }

  const stateHash = world.state_hash();
  assert.equal(stateHash, recording.stateHash);
  const bodiesAtEnd = JSON.parse(world.retirement_diagnostics());
  const awake = bodiesAtEnd.filter(body => !body.sleeping);
  assert.equal(awake.length, rows.at(-1).activeBodies);
  assert.equal(bodiesAtEnd.length, rows.at(-1).bodyCount);

  console.log(JSON.stringify({
    command, node: process.version, commit, browserRecord,
    glueSha256: sha256(glue), wasmSha256, citySha256: sha256(city),
    recording, stateHash,
    end: {
      ...rows.at(-1),
      awakeTimersAtLeast500ms: awake.filter(body => body.eligibleSeconds >= 0.5).length,
      awakeTimersBelow125ms: awake.filter(body => body.eligibleSeconds < 0.125).length,
      awakeTimerZeroIds: awake.filter(body => body.eligibleSeconds === 0).map(body => body.bodyId),
    },
    last60Steps: rows,
    timerSamples,
    bodiesAtEnd,
  }, null, 2));
} finally {
  world.free();
}
