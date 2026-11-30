import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { lagoonHeightmap, lagoonHeight } from "../../src/engine-v2/lagoonTerrain.ts";
import init, { World } from "../../public/engine-v2/simd/hestia_core.js";

const binary = new URL("../../public/engine-v2/simd/hestia_core_bg.wasm", import.meta.url);
await init({ module_or_path: await readFile(binary) });

let previous;
for (const seed of [17845293, 781346]) {
  const heights = lagoonHeightmap(seed);
  assert.deepEqual(heights, lagoonHeightmap(seed));
  if (previous) assert.notDeepEqual(heights, previous);
  previous = heights;
  const world = World.lagoon(BigInt(seed), heights);
  const snapshot = world.take_changes();
  try {
    const keys = snapshot.block_keys(), bits = snapshot.block_bits();
    const columns = new Uint8Array(512*512);
    for (let block = 0; block < keys.length/3; block++) {
      for (let cell = 0; cell < 4096; cell++) {
        if (!(bits[block*512 + (cell >> 3)] & (1 << (cell & 7)))) continue;
        const x = keys[block*3]*16 + (cell & 15);
        const z = keys[block*3+2]*16 + (cell >> 8);
        columns[x + 512*z]++;
      }
    }
    assert.deepEqual(columns, heights, "Core column occupancy differs from the landscape");
    for (let p=0; p<512; p++) {
      for (const [x,z] of [[p,0],[p,511],[0,p],[511,p]]) {
        assert.equal(columns[x+512*z]/8, lagoonHeight((x+.5)/8, (z+.5)/8, seed));
      }
    }
    console.log({seed, columns: columns.length, blocks: keys.length/3, cells: columns.reduce((a,b)=>a+b,0)});
  } finally {
    snapshot.free();
    world.free();
  }
}
