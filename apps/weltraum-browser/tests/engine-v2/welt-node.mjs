import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import init, { Environment } from "../../public/engine-v2-umwelt/hestia_umwelt.js";
import initCore, { World } from "../../public/engine-v2/simd/hestia_core.js";
import { encodeLagoonTerrain, lagoonDefaultSeed } from "../../src/engine-v2/lagoonTerrain.ts";

const wasm = async name => readFile(new URL("../../public/"+name+"_bg.wasm", import.meta.url));
await init({module_or_path:await wasm("engine-v2-umwelt/hestia_umwelt")});
await initCore({module_or_path:await wasm("engine-v2/simd/hestia_core")});
const source = World.heightfield(BigInt(lagoonDefaultSeed), encodeLagoonTerrain(lagoonDefaultSeed), World.material_id("stone"));
const world = new Environment(1, lagoonDefaultSeed);
const resumed = new Environment(1, lagoonDefaultSeed);
const timings = [], samples = [];
try {
  for (let tick = 0; tick <= 660; tick++) {
    if (tick === 601) source.submit_sphere(96,24,336,16,0);
    if (tick) assert.equal(JSON.parse(source.step()).step,tick);
    const delta = source.take_changes();
    const keys = delta.block_keys(), bits = delta.block_bits();
    delta.free();
    const start = performance.now();
    world.step(tick,keys,bits,[],[],[]);
    const ms = performance.now()-start;
    if (tick) {
      timings.push(ms);
      assert(world.work()<=65536);
    }
    if (tick === 300) resumed.load(world.save());
    if (tick > 300) resumed.step(tick,keys,bits,[],[],[]);
    if (tick===0 || tick===600 || tick===660) {
      const checksum=world.checksum().toString(16).padStart(16,"0");
      if (tick>300) assert.equal(resumed.checksum(),world.checksum());
      samples.push({tick,checksum,occupied:world.occupied(),pending:world.pending(),ms});
    }
  }
  assert(samples[2].occupied < samples[1].occupied);
  assert.deepEqual(world.save(),resumed.save());
  console.log(JSON.stringify({host:JSON.parse(process.env.HESTIA_WELT_HOST), samples, core:source.state_hash(),
    max:Math.max(...timings),mean:timings.reduce((a,b)=>a+b)/timings.length, timings},null,2));
} finally {
  resumed.free();
  world.free();
  source.free();
}
