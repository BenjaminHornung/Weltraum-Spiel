import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";

const block = await readFile(new URL("../../apps/weltraum-browser/src/engine-v2/city/city-block.bin", import.meta.url));
const containers = await readFile(new URL("../../apps/weltraum-browser/src/engine-v2/city/container-stack.bin", import.meta.url));

function tip(ToyContainer) {
  const toy = new ToyContainer(containers);
  try {
    const poses = createHash("sha256");
    assert.equal(toy.instanceCount, 5);
    const instances = Array.from({ length: toy.instanceCount }, (_, i) => i);
    const held = instances.map(i => toy.pose(i));
    const geometries = instances.map(i => toy.cells(i));
    const cells = geometries.reduce((sum, xyz) => sum + xyz.length / 3, 0);
    assert.ok(geometries.every(xyz => xyz.length > 0 && xyz.length % 3 === 0));
    assert.equal(cells, toy.cellCount);
    assert.equal(cells, 74_240);
    for (const i of instances) assert.equal(toy.materials(i).length, geometries[i].length / 3);
    toy.step();
    assert.deepEqual(instances.map(i => toy.pose(i)), held);
    assert.equal(toy.released, false);
    assert.equal(toy.stepCount, 0);
    toy.release();
    let movingSteps = 0;
    let maxTiltDeg = 0;
    const durations = [];
    for (let i = 0; i < 1200 && !toy.settled; i++) {
      toy.step();
      for (const index of instances) {
        const pose = toy.pose(index);
        assert.equal(pose.length, 7);
        assert.ok(pose.every(Number.isFinite));
        const up = 1 - 2 * (pose[3] ** 2 + pose[5] ** 2);
        maxTiltDeg = Math.max(maxTiltDeg, Math.acos(Math.max(-1, Math.min(1, up))) * 180 / Math.PI);
        poses.update(new Uint8Array(pose.buffer, pose.byteOffset, pose.byteLength));
      }
      movingSteps += Number(toy.moving);
      durations.push(toy.stepMs);
    }
    assert.ok(toy.settled && movingSteps > 0);
    const tipped = instances.filter(i => {
      const pose = toy.pose(i);
      return 1 - 2 * (pose[3] ** 2 + pose[5] ** 2) < 0.3;
    }).length;
    assert.ok(maxTiltDeg > 1);
    assert.equal(tipped, 0);
    assert.equal(toy.particleCells, 0);
    assert.ok(durations.every(ms => Number.isFinite(ms) && ms >= 0));
    durations.sort((a, b) => a - b);
    return {
      instances: toy.instanceCount, tipped, maxTiltDeg, steps: toy.stepCount, movingSteps, cells, particleCells: toy.particleCells,
      poseTraceSha256: poses.digest("hex"), p95StepMs: durations[Math.ceil(durations.length * 0.95) - 1],
    };
  } finally {
    toy.free();
  }
}

for (const variant of ["scalar", "simd"]) {
  const dir = new URL(`../../apps/weltraum-browser/public/engine-v2/${variant}/`, import.meta.url);
  const { default: init, validateVoxelScene, validateCityStandingRule, ToyContainer } = await import(new URL("hestia_core.js", dir));
  const wasm = await readFile(new URL("hestia_core_bg.wasm", dir));
  await init({ module_or_path: wasm });
  assert.equal(validateVoxelScene(block), true);
  const standingRulePassed = validateCityStandingRule(block);
  assert.equal(standingRulePassed, false, "regression: original S01 must enter the geometry preview");
  assert.throws(() => validateVoxelScene(block.subarray(0, 23)), /header/);
  assert.throws(() => new ToyContainer(block), /expected the delivered P03/);
  if (process.argv[2]) {
    const assets = (await readdir(process.argv[2])).filter(name => name.endsWith(".hcit")).sort();
    assert.equal(assets.length, 25);
    for (const name of assets) {
      assert.equal(validateVoxelScene(await readFile(join(process.argv[2], name))), true, name);
    }
    console.log(JSON.stringify({ variant, floorConnectedIndividualAssets: assets.length }));
  }
  const first = tip(ToyContainer);
  assert.equal(tip(ToyContainer).poseTraceSha256, first.poseTraceSha256);
  console.log(JSON.stringify({ variant, wasmSha256: createHash("sha256").update(wasm).digest("hex"), standingRulePassed, ...first }));
}
