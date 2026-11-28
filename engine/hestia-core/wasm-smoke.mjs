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

for (const shape of [0, 1]) {
  const initialMemory = memory.buffer.byteLength;
  const start = performance.now();
  const world = new World(17845293n, shape);
  const setupMs = performance.now() - start;
  const worldMemory = memory.buffer.byteLength;
  try {
    const initial = world.take_changes();
    const keys = initial.block_keys();
    const bits = initial.block_bits();
    initial.free();
    assert.ok(keys instanceof Int32Array && keys.length > 0);
    assert.ok(bits instanceof Uint8Array && bits.length === (keys.length / 3) * 512);

    world.submit(1, 112, 31, 80);
    const report = JSON.parse(world.step());
    assert.equal(report.step, 1);
    assert.equal(report.removedCells, 5000);
    assert.ok(report.newBodies > 24);
    assert.ok(report.movingBodies >= report.newBodies / 2);

    const changes = world.take_changes();
    const changedKeys = changes.block_keys();
    const changedBits = changes.block_bits();
    const ids = changes.body_ids();
    const origins = changes.body_origins();
    const offsets = changes.body_offsets();
    const cells = changes.body_cells();
    assert.equal(changes.removed_ids().length, 0);
    changes.free();
    assert.ok(changedKeys.length > 0 && changedBits.length === (changedKeys.length / 3) * 512);
    assert.ok(ids instanceof Uint32Array && ids.length === report.newBodies);
    assert.ok(origins instanceof Int32Array && origins.length === ids.length * 3);
    assert.ok(offsets instanceof Uint32Array && offsets.length === ids.length + 1);
    assert.ok(cells instanceof Int32Array && cells.length === offsets.at(-1) * 3);

    const initialBlockIndex = new Map();
    for (let i = 0; i < keys.length / 3; i++) {
      initialBlockIndex.set(keys.subarray(i * 3, i * 3 + 3).join(","), i);
    }
    let occupiedBefore = 0;
    for (let i = 0; i < changedKeys.length; i += 3) {
      const index = initialBlockIndex.get(changedKeys.subarray(i, i + 3).join(","));
      assert.notEqual(index, undefined);
      occupiedBefore += cellCount(bits.subarray(index * 512, index * 512 + 512));
    }
    assert.equal(occupiedBefore - cellCount(changedBits), report.removedCells + offsets.at(-1));

    const bodyStates = world.bodies();
    assert.deepEqual(bodyStates.ids(), ids);
    const poses = bodyStates.poses();
    assert.ok(poses instanceof Float32Array && poses.length === 7 * ids.length);
    assert.ok(poses.every(Number.isFinite));
    const sleeping = bodyStates.sleeping();
    assert.ok(sleeping instanceof Uint8Array && sleeping.length === ids.length);
    bodyStates.free();

    // A 25 cm drop rules out contact jitter or motion from a shallow floor sink.
    for (let step = 2; step <= 15; step++) world.step();
    const falling = world.bodies();
    const fallingPoses = falling.poses();
    falling.free();
    const dropped = Array.from(ids, (_, i) => origins[3 * i + 1] * 0.125 - fallingPoses[7 * i + 1])
      .filter(drop => drop > 0.25).length;
    assert.ok(dropped >= ids.length / 2, `${dropped}/${ids.length} bodies fell 25 cm`);

    let settledAt = 0;
    for (let step = 16; step <= 540; step++) {
      const current = JSON.parse(world.step());
      if (current.movingBodies !== 0) continue;
      const states = world.bodies();
      const sleeping = states.sleeping().every(value => value === 1);
      states.free();
      if (sleeping) {
        settledAt = step;
        break;
      }
    }
    assert.ok(settledAt > 0, "all bodies must settle within nine simulated seconds");

    const sizes = Array.from(ids, (_, i) => offsets[i + 1] - offsets[i]);
    const chips = sizes.filter(size => size === 1).length;
    console.log(JSON.stringify({
      variant, shape: shape === 0 ? "compound" : "voxels", dropped, settledAt,
      setupMs, initialMemory, worldMemory, initialBlocks: keys.length / 3,
      changedBlocks: changedKeys.length / 3, report,
      fragments: ids.length - chips, chips, transferredCells: offsets.at(-1),
    }));
  } finally {
    world.free();
  }
}
