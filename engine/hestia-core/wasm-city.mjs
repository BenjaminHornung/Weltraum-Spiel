import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";

const block = await readFile(new URL("../../apps/weltraum-browser/src/engine-v2/city/city-block.bin", import.meta.url));
const containers = await readFile(new URL("../../apps/weltraum-browser/src/engine-v2/city/container-stack.bin", import.meta.url));

function tip(ToyContainer, gripper = false) {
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
    if (gripper) toy.rotateAndRelease();
    else toy.release();
    const releasePoses = instances.map(i => toy.pose(i));
    assert.equal(toy.stepCount, 0);
    if (gripper) {
      for (const pose of releasePoses) {
        const up = 1 - 2 * (pose[3] ** 2 + pose[5] ** 2);
        assert.ok(Math.abs(up - Math.SQRT1_2) < 0.0001 && up > 0.3);
      }
    }
    let movingSteps = 0;
    let maxTiltDeg = 0;
    let firstTippedStep = null;
    const durations = [];
    for (let i = 0; i < 1200 && !toy.settled; i++) {
      toy.step();
      for (const index of instances) {
        const pose = toy.pose(index);
        assert.equal(pose.length, 7);
        assert.ok(pose.every(Number.isFinite));
        const up = 1 - 2 * (pose[3] ** 2 + pose[5] ** 2);
        if (up < 0.3) firstTippedStep ??= toy.stepCount;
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
    if (gripper) assert.ok(tipped > 0 && firstTippedStep > 0);
    else assert.equal(tipped, 0);
    const meanOriginDropM = instances.reduce((sum, i) => sum + releasePoses[i][1] - toy.pose(i)[1], 0) / instances.length;
    if (gripper) assert.ok(meanOriginDropM > 0.125);
    assert.equal(toy.particleCells, 0);
    assert.ok(durations.every(ms => Number.isFinite(ms) && ms >= 0));
    durations.sort((a, b) => a - b);
    return {
      instances: toy.instanceCount, tipped, firstTippedStep, maxTiltDeg, meanOriginDropM, steps: toy.stepCount, movingSteps, cells, particleCells: toy.particleCells,
      poseTraceSha256: poses.digest("hex"), p95StepMs: durations[Math.ceil(durations.length * 0.95) - 1],
    };
  } finally {
    toy.free();
  }
}

function idleRun(CityViewWorld, memory) {
  const started = performance.now();
  const world = new CityViewWorld(17845293n, block);
  const buildMs = performance.now() - started;
  try {
    const initial = world.take_changes();
    try {
      assert.ok(initial.block_keys().length > 0);
      assert.ok(initial.material_block_keys().length > 0);
    } finally { initial.free(); }
    for (let step = 1; step <= 120; step++) {
      const row = JSON.parse(world.step());
      assert.equal(row.step, step);
      assert.equal(row.initialCells, 2_946_022);
      assert.equal(row.terrainCells, row.initialCells);
      for (const field of ["bodyCount", "particles", "bodyCells", "particleCells",
        "directRemovedCellsTotal", "stabilityReleasedCells", "fragmentCellsTotal"]) assert.equal(row[field], 0, field);
      world.take_changes().free();
    }
    return { buildMs, stateHash: world.state_hash(), steps: 120, terrainCells: 2_946_022,
      wasmLinearMemoryBytes: memory.buffer.byteLength };
  } finally { world.free(); }
}

for (const variant of ["scalar", "simd"]) {
  const dir = new URL(`../../apps/weltraum-browser/src/engine-v2/city/${variant}/`, import.meta.url);
  const { default: init, validateVoxelScene, validateCityStandingRule, CityViewWorld, ToyContainer } = await import(new URL("hestia_core.js", dir));
  const wasm = await readFile(new URL("hestia_core_bg.wasm", dir));
  const { memory } = await init({ module_or_path: wasm });
  assert.equal(validateVoxelScene(block), true);
  const standingRulePassed = validateCityStandingRule(block);
  assert.equal(standingRulePassed, true, "original S01 must pass the strict initial standing check");
  const idle = [idleRun(CityViewWorld, memory), idleRun(CityViewWorld, memory)];
  assert.equal(idle[0].stateHash, idle[1].stateHash);
  console.log(JSON.stringify({ variant, standingRulePassed, idle }));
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
  const gripper = tip(ToyContainer, true);
  assert.equal(tip(ToyContainer, true).poseTraceSha256, gripper.poseTraceSha256);
  console.log(JSON.stringify({ variant, wasmSha256: createHash("sha256").update(wasm).digest("hex"), standingRulePassed, ...first, gripper }));
}
