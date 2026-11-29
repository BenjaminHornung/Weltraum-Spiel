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

    if (kind === "M") world.submit(1, 112, 31, 80);
    else world.submit_sphere(112, 31, 80, 14, 2);

    let removed = 0;
    let released = 0;
    let particleGroups = 0;
    let particleCells = 0;
    let moving = 0;
    let returned = 0;
    let done = false;
    let peakBatch = 0;
    for (let i = 0; i < 180; i++) {
      const report = JSON.parse(world.step());
      if (i === 0) {
        assert.equal(report.newBodies, 0);
        assert.equal(report.removedCells, kind === "M" ? 5000 : 4992);
      }
      peakBatch = Math.max(peakBatch, report.releasedBodies);
      assert.equal(report.initialCells, report.terrainCells + report.bodyCells + report.particleCells + report.directRemovedCellsTotal);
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
      const positions = changes.particle_positions();
      const velocities = changes.particle_velocities();
      changes.free();
      assert.ok(local instanceof Int32Array && local.length === offsets.at(-1) * 3);
      assert.ok(counts instanceof Uint32Array);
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
      assert.equal(terrainLoss, report.removedCells + local.length / 3 + discardedCells - returnedCells);
      assert.equal(ids.length, report.newBodies);
      assert.equal(counts.length, report.particles);
      released += ids.length;
      returned += removedIds.length;
      particleGroups += counts.length;
      particleCells += discardedCells;
      if (report.releaseQueueLength === 0 && report.generationPending === 0 && report.connectivityPending === 0
          && released > 0 && moving > 0) {
        const snapshot = world.bodies();
        assert.ok(snapshot.poses().every(Number.isFinite));
        snapshot.free();
        done = true;
        break;
      }
    }
    assert.ok(done, `${kind} must complete the release queue and move bodies`);
    assert.ok(peakBatch > 1);
    assert.ok(particleGroups > 0);
    console.log(JSON.stringify({ variant, kind, removed, released, particleGroups, particleCells, moving, returned, peakBatch, wasmMemoryBytes: memory.buffer.byteLength }));
  } finally {
    world.free();
  }
}

const hall = new World(17845293n, 2);
hall.take_changes().free();
hall.submit_remove_supports();
let floorDamage = 0;
let bodyDamage = 0;
let roofReleased = false;
try {
  for (let step = 0; step < 250; step++) {
    const report = JSON.parse(hall.step());
    assert.equal(report.directRemovedCellsTotal, 3200);
    assert.equal(report.initialCells, report.terrainCells + report.bodyCells + report.particleCells + report.directRemovedCellsTotal);
    assert.equal(report.initialMassKg, report.terrainMassKg + report.bodyMassKg + report.particleMassKg + report.directRemovedMassKg);
    floorDamage += report.impactTerrainCells;
    bodyDamage += report.impactBodyCells;
    roofReleased ||= report.bodyCells === 200000;
    hall.take_changes().free();
    if (roofReleased && floorDamage > 0 && bodyDamage > 0) break;
  }
  assert.ok(roofReleased && floorDamage > 0 && bodyDamage > 0, "roof release and both contact damage paths");
  console.log(JSON.stringify({ variant, kind: "einsturz", supportsRemoved: 3200, roofCells: 200000, floorDamage, bodyDamage }));
} finally {
  hall.free();
}
