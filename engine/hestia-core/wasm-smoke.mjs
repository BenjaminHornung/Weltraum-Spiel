import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const variant = process.argv[2];
assert.ok(variant === "scalar" || variant === "simd", "choose scalar or simd");
const directory = new URL(`../../apps/weltraum-browser/public/engine-v2/${variant}/`, import.meta.url);
const { default: init, World } = await import(new URL("hestia_core.js", directory));
const module = await WebAssembly.compile(await readFile(new URL("hestia_core_bg.wasm", directory)));
const features = WebAssembly.Module.customSections(module, "target_features");
assert.equal(features.some(section => new TextDecoder().decode(section).includes("+\x07simd128")), variant === "simd");
const { memory } = await init({ module_or_path: module });

function cellCount(bits) {
  let count = 0;
  for (let byte of bits) {
    while (byte !== 0) {
      byte &= byte - 1;
      count++;
    }
  }
  return count;
}

function assertDirectRemoval(report, expected) {
  const removed = report.directRemovedCellsTotal;
  assert.ok(removed <= expected);
  if (report.editsWaiting + report.editsInProgress === 0) {
    assert.equal(removed, expected);
  }
  return removed;
}

for (const kind of ["M", "sphere"]) {
  const world = new World(17845293n);
  try {
    const blocks = new Map();
    const owners = new Map();
    const initial = world.take_changes();
    const initialKeys = initial.block_keys();
    const initialBits = initial.block_bits();
    initial.free();
    assert.ok(initialKeys instanceof Int32Array);
    assert.ok(initialBits instanceof Uint8Array && initialBits.length === initialKeys.length / 3 * 512);
    for (let i = 0; i < initialKeys.length / 3; i++) {
      blocks.set(initialKeys.subarray(3 * i, 3 * i + 3).join(","), cellCount(initialBits.subarray(512 * i, 512 * i + 512)));
    }

    if (kind === "M") world.submit(1, 112, 51, 80);
    else world.submit_sphere(112, 51, 80, 14, 2);

    const cutCells = kind === "M" ? 5000 : 4992;
    let removed = 0;
    let released = 0;
    let particleGroups = 0;
    let particleCells = 0;
    let pendingImpactCells = 0;
    let moving = 0;
    let returned = 0;
    let done = false;
    let peakBatch = 0;
    let releaseSteps = 0;
    for (let i = 0; i < 180; i++) {
      const report = JSON.parse(world.step());
      if (i === 0) {
        assert.equal(report.newBodies, 0);
      }
      assertDirectRemoval(report, cutCells);
      peakBatch = Math.max(peakBatch, report.releasedBodies);
      assert.equal(report.initialCells, report.terrainCells + report.bodyCells + report.particleCells +
        report.directRemovedCellsTotal + report.implicitLostCellsTotal);
      moving = Math.max(moving, report.movingBodies);
      removed += report.removedCells;
      const changes = world.take_changes();
      const keys = changes.block_keys();
      const bits = changes.block_bits();
      const ids = changes.body_ids();
      const local = changes.body_cells();
      const offsets = changes.body_offsets();
      const removedIds = changes.removed_ids();
      const counts = changes.particle_cell_counts();
      const materials = changes.particle_material_ids();
      const positions = changes.particle_positions();
      const velocities = changes.particle_velocities();
      changes.free();
      assert.ok(local instanceof Int32Array && local.length === offsets.at(-1) * 3);
      assert.ok(counts instanceof Uint32Array);
      assert.ok(counts.every(count => count > 0 && count <= 64));
      assert.ok(materials instanceof Uint8Array && materials.length === counts.length);
      assert.ok(materials.every(id => id > 0));
      assert.ok(positions instanceof Float32Array && positions.length === counts.length * 3);
      assert.ok(velocities instanceof Float32Array && velocities.length === positions.length);
      const discardedCells = counts.reduce((sum, count) => sum + count, 0);
      let returnedCells = 0;
      for (const id of removedIds) {
        assert.ok(owners.has(id));
        returnedCells += owners.get(id);
        owners.delete(id);
      }
      for (let j = 0; j < ids.length; j++) {
        assert.ok(!owners.has(ids[j]));
        owners.set(ids[j], offsets[j + 1] - offsets[j]);
      }
      let terrainLoss = 0;
      for (let j = 0; j < keys.length / 3; j++) {
        const key = keys.subarray(j * 3, j * 3 + 3).join(",");
        const occupied = cellCount(bits.subarray(j * 512, j * 512 + 512));
        terrainLoss += (blocks.get(key) ?? 0) - occupied;
        blocks.set(key, occupied);
      }
      const implicitLost = report.implicitLosses.reduce((sum, loss) => sum + loss.cellCount, 0);
      assert.equal(terrainLoss, report.removedCells + local.length / 3 + discardedCells + implicitLost - returnedCells +
        report.pendingImpactCells - pendingImpactCells);
      pendingImpactCells = report.pendingImpactCells;
      assert.equal(ids.length, report.newBodies);
      assert.equal(counts.length, report.particles);
      released += ids.length;
      returned += removedIds.length;
      particleGroups += counts.length;
      particleCells += discardedCells;
      if (report.editsWaiting + report.editsInProgress === 0
          && report.releaseQueueLength === 0 && report.generationPending === 0 && report.connectivityPending === 0
          && released > 0 && moving > 0) {
        const snapshot = world.bodies();
        assert.ok(snapshot.poses().every(Number.isFinite));
        snapshot.free();
        done = true;
        releaseSteps = i + 1;
        break;
      }
    }
    assert.ok(done, `${kind} must complete the release queue and move bodies`);
    assert.equal(removed, cutCells);
    assert.ok(peakBatch > 1);
    assert.ok(particleGroups > 0);
    console.log(JSON.stringify({ variant, kind, removed, released, particleGroups, particleCells, moving, returned, peakBatch, releaseSteps, wasmMemoryBytes: memory.buffer.byteLength }));
  } finally {
    world.free();
  }
}

for (const {kind, terrain, cutCells, wholeCells} of [
  {kind: "halle", terrain: 2, cutCells: 1152, wholeCells: 100352},
  {kind: "turm", terrain: 3, cutCells: 4608, wholeCells: 50688},
]) {
  const world = new World(17845293n, terrain);
  world.take_changes().free();
  world.submit_structure_blast();
  let floorDamage = 0;
  let bodyDamage = 0;
  let bodyFragments = 0;
  let firstHeight;
  let fallM = 0;
  let tiltDegrees = 0;
  let tipCornerM = Infinity;
  let splitStep = 0;
  let removed = 0;
  try {
    for (let step = 0; step < 280; step++) {
      const report = JSON.parse(world.step());
      removed = assertDirectRemoval(report, cutCells);
      assert.ok(report.maxTerrainPenetrationM <= 0.25, `${kind} penetrated ${report.maxTerrainPenetrationM} m`);
      assert.equal(report.initialCells, report.terrainCells + report.bodyCells + report.particleCells +
        report.directRemovedCellsTotal + report.implicitLostCellsTotal);
      assert.equal(report.initialMassKg, report.terrainMassKg + report.bodyMassKg + report.particleMassKg +
        report.directRemovedMassKg + report.implicitLostMassKg);
      if (report.bodyCells === wholeCells && !bodyDamage && !report.impactBodyCells) {
        assert.equal(report.bodyCount, 1);
        const snapshot = world.bodies();
        const pose = snapshot.poses();
        snapshot.free();
        firstHeight ??= pose[1];
        fallM = Math.max(fallM, firstHeight - pose[1]);
        if (kind === "turm") {
          const [qx, qy, qz, qw] = pose.subarray(3, 7);
          const axisY = 1 - 2 * (qx * qx + qz * qz);
          const sideY = 2 * (qx * qy + qw * qz);
          const depthY = 2 * (qy * qz - qw * qx);
          tiltDegrees = Math.max(tiltDegrees, Math.acos(Math.max(-1, Math.min(1, axisY))) * 180 / Math.PI);
          tipCornerM = Math.min(tipCornerM, pose[1] + 11 * axisY + 3 * Math.min(0, sideY) + 3 * Math.min(0, depthY));
        }
      }
      floorDamage += report.impactTerrainCells;
      bodyDamage += report.impactBodyCells;
      bodyFragments += report.impactBodyFragments;
      world.take_changes().free();
      if (bodyFragments > 1 && floorDamage > 0) {
        splitStep = step + 1;
        break;
      }
    }
    assert.ok(firstHeight !== undefined && bodyFragments > 1 && floorDamage > 0, kind + " must detach in one piece and break on the floor");
    assert.equal(removed, cutCells);
    assert.ok(kind === "halle" ? fallM > 3.9 : tiltDegrees > 80 && tipCornerM < 0.40);
    console.log(JSON.stringify({ variant, kind, cutCells, wholeCells, fallM, tiltDegrees, tipCornerM, splitStep, floorDamage, bodyDamage, bodyFragments }));
  } finally {
    world.free();
  }
}

const plate = new World(17845293n, 5);
try {
  plate.take_changes().free();
  plate.submit_structure_blast();
  let startHeight;
  let fallM = 0;
  let peakMoving = 0;
  let removed = 0;
  for (let step = 1; step <= 240; step++) {
    const report = JSON.parse(plate.step());
    removed = assertDirectRemoval(report, 144);
    assert.ok(report.maxTerrainPenetrationM <= 0.25);
    assert.equal(report.initialCells, report.terrainCells + report.bodyCells +
      report.directRemovedCellsTotal + report.implicitLostCellsTotal);
    assert.equal(report.initialMassKg, report.terrainMassKg + report.bodyMassKg +
      report.directRemovedMassKg + report.implicitLostMassKg);
    assert.equal(report.impactTerrainCells + report.impactBodyCells + report.impactBodyFragments + report.particleCells, 0);
    if (report.bodyCount > 0) {
      assert.equal(report.bodyCount, 1);
      assert.equal(report.bodyCells, 100352);
      const snapshot = plate.bodies();
      const y = snapshot.poses()[1];
      snapshot.free();
      startHeight ??= y;
      fallM = Math.max(fallM, startHeight - y);
      peakMoving = Math.max(peakMoving, report.movingBodies);
    }
    plate.take_changes().free();
  }
  assert.equal(peakMoving, 1, "plate must move after release");
  assert.equal(removed, 144);
  assert.ok(fallM > 0.49 && fallM < 0.53, `expected a 0.5 m drop, got ${fallM}`);
  console.log(JSON.stringify({ variant, kind: "platte", cutCells: 144, wholeCells: 100352, fallM, impactCells: 0, impactFragments: 0 }));
} finally {
  plate.free();
}
