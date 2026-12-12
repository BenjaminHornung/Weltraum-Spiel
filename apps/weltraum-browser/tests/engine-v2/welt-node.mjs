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
const timings = [], samples = [], flow = [];
let lastVolume, lastBoundary,lastRunoff;
const center = 90 + 512 * 331;
const solid = new Uint16Array(8);
let level = 0;
try {
  for (let tick = 0; tick <= 7200; tick++) {
    if (tick === 601) source.submit_sphere(90,24,331,14,2);
    if (tick) assert.equal(JSON.parse(source.step()).step,tick);
    const delta = source.take_changes();
    const keys = delta.block_keys(), bits = delta.block_bits();
    for (let k=0;k<keys.length;k+=3) {
      if (keys[k]!==5 || keys[k+2]!==20 || keys[k+1]<0 || keys[k+1]>7) continue;
      const by=keys[k+1];
      solid[by]=0;
      for (let y=0;y<16;y++) {
        const bit=10+16*y+256*11;
        if (bits[(k/3)*512+(bit>>>3)] & (1<<(bit&7))) solid[by] |= 1<<y;
      }
    }
    delta.free();
    const start = performance.now();
    world.step(tick,keys,bits,[],[],[]);
    const water = world.surfaces(tick === 0);
    const ms = performance.now()-start;
    for (let i=0; i<water.length; i+=5) {
      if (water[i] === center) level = 32 - Math.clz32(water[i+1]);
    }
    const volume=Number(world.water_volume()), boundary=Number(world.water_boundary());
    const runoff=Number(world.runoff());
    if (tick) assert.equal(volume-lastVolume, boundary-lastBoundary+runoff-lastRunoff);
    lastRunoff=runoff;
    lastVolume=volume; lastBoundary=boundary;
    if (tick) {
      timings.push(ms);
      assert(world.work()<=65536);
    }
    if (tick === 300) resumed.load(world.save());
    if (tick > 300) {
      resumed.step(tick,keys,bits,[],[],[]);
      assert.deepEqual(resumed.surfaces(false),water);
    }
    if (tick===615) resumed.load(world.save());
    if (tick>=600) flow.push({tick,level,volume,boundary,pending:world.water_pending(),work:world.water_work(),
      terrain:(solid[0]+solid[1]*65536).toString(16),ms});
    if (tick===0 || tick%600===0 || tick===660) {
      const checksum=world.checksum().toString(16).padStart(16,"0");
      if (tick>300) assert.equal(resumed.checksum(),world.checksum());
      samples.push({tick,checksum,occupied:world.occupied(),pending:world.pending(),ms,volume,boundary,level});
    }
  }
  assert(samples[2].occupied < samples[1].occupied);
  assert.equal(samples[3].level,24,"Ufer vor Verdrängung");
  assert.equal(flow.at(-1).level,24,"Ufer nach Verdrängung");
  assert.deepEqual(world.save(),resumed.save());
  console.log(JSON.stringify({host:JSON.parse(process.env.HESTIA_WELT_HOST), samples, core:source.state_hash(),
    max:Math.max(...timings),mean:timings.reduce((a,b)=>a+b)/timings.length, timings, flow},null,2));
} finally {
  resumed.free();
  world.free();
  source.free();
}
