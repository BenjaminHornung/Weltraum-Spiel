import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { encodeLagoonTerrain, lagoonDefaultSeed, lagoonWaterY } from "../../src/engine-v2/lagoonTerrain.ts";
import { lagoonCoreCells } from "../../src/engine-v2/lagoonRocks.ts";
import { cellMeters } from "../../src/engine-v2/protocol.ts";

const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const columns = lagoonCoreCells ** 2;
const sea = lagoonWaterY / cellMeters;
function scan(seed) {
  const data = encodeLagoonTerrain(seed);
  const surface = data.slice(0, columns);
  const spans = new DataView(data.buffer, columns + 4);
  const undercuts = new Set();
  for (let i=0; i<spans.byteLength; i+=6) {
    const index = spans.getUint32(i,true);
    const bottom = spans.getUint8(i+4), top = spans.getUint8(i+5);
    assert(index < columns && bottom < top && top <= 128);
    if (bottom > surface[index]) undercuts.add(index);
    surface[index] = Math.max(surface[index],top);
  }
  assert(undercuts.size>0);
  const land = surface.map(h=>Number(h>sea));
  const dry = land.reduce((a,b)=>a+b,0);
  assert(dry>0 && dry<columns);
  assert(surface.every(h=>h>0 && h<=128));
  return {seed, dry, submergedOrLevel:columns-dry, undercuts:undercuts.size, terrain:sha(data), shore:sha(land)};
}
const seeds = [lagoonDefaultSeed,0,42,4294967295];
const results = seeds.map(scan);
assert.equal(new Set(results.map(r=>r.shore)).size, seeds.length);
assert.deepEqual(scan(seeds[0]), results[0]); // Rebuild after eviction from the terrain cache.
console.log(JSON.stringify({results,repeatAfterEviction:true},null,2));
