import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";

// Two adjacent columns (4 + 1 cells) and one laterally supported LGN1 rock cell.
const input = new Uint8Array(512 * 512 + 10);
input.set([4, 1]);
input.set([76, 71, 78, 1, 1, 0, 0, 0, 3, 4], 512 * 512);

const comparable = [];
for (const variant of ["scalar", "simd"]) {
  const dir = new URL(`../../apps/weltraum-browser/public/engine-v2/${variant}/`, import.meta.url);
  const { World, default: init } = await import(new URL("hestia_core.js", dir));
  const binary = await readFile(new URL("hestia_core_bg.wasm", dir));
  await init({ module_or_path: binary });
  const stone = World.material_id("stone");
  const sand = World.material_id("sand");
  assert.deepEqual([World.material_id("air"), stone, World.material_id("hallFloor"), sand], [0, 1, 7, 8]);
  assert.throws(() => World.material_id("Sand"), /unknown material/);
  assert.throws(() => World.material_id("unbekannt"), /unknown material/);
  for (const id of [0, 255, 257, 1.5, NaN]) {
    assert.throws(() => World.heightfield(42n, input, id), /material/);
  }
  const legacy = World.lagoon(42n, input);
  const worlds = [World.heightfield(42n, input, stone), World.heightfield(42n, input, sand)];
  try {
    assert.equal(legacy.state_hash(), worlds[0].state_hash());
    const observations = worlds.map((world, i) => {
      const base = i === 0 ? stone : sand;
      const samples = [[0, 3, 0], [1, 0, 0], [1, 3, 0], [1, 1, 0], [511, 127, 511]]
        .map(cell => world.terrain_material_at(...cell));
      assert.deepEqual(samples, [base, base, stone, 0, 0]);
      const report = JSON.parse(world.step());
      assert.equal(report.initialCells, 6);
      assert.equal(report.terrainCells, 6);
      assert.equal(report.terrainMassKg, report.initialMassKg);
      assert.equal(report.initialMassKg, (i === 0 ? 6 * 2400 : 5 * 1200 + 2400) / 512);
      return { samples, cells: report.terrainCells, massKg: report.terrainMassKg, stateHash: world.state_hash() };
    });
    comparable.push(observations);
    console.log(JSON.stringify({ variant, wasmSha256: createHash("sha256").update(binary).digest("hex"), observations }));
  } finally {
    legacy.free();
    for (const world of worlds) world.free();
  }
}
assert.deepEqual(comparable[0], comparable[1]);
