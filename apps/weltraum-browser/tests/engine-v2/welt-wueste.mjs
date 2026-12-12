import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { terrainForProfile } from "../../src/engine-v2/lagoonTerrain.ts";
import { buildLandscape } from "../../src/engine-v2/lagoonLandscape.ts";
import { parseTerrainProfile, terrainBounds, coreMaterialColumns, loadTerrainProfileAssets } from "../../src/engine-v2/terrains/terrainProfile.ts";
import data from "../../src/engine-v2/terrains/wueste-profile.json" with {type:"json"};
const profile=parseTerrainProfile(data);
await loadTerrainProfileAssets(profile,url=>readFile(url));
const digest=bytes=>createHash("sha256").update(bytes).digest("hex");
const runs=[];
for (const seed of [2101,4202,2101]) {
  const started=performance.now();
  const terrain=terrainForProfile(seed,profile);
  const land=buildLandscape(terrain,0,terrainBounds(profile));
  const loaded=performance.now()-started;
  const {offsets,runs:values}=coreMaterialColumns(profile);
  const core=digest(Buffer.concat([Buffer.from(offsets.buffer),Buffer.from(values.buffer)]));
  const hash=createHash("sha256");
  let maxY=0,steps=0,stone=0,sand=0,maximumSeam=0;
  for(const {faces} of land.chunks.values()){
    const data=new Float32Array(faces);
    hash.update(data);
    for(let i=0;i<faces.length;i+=6) {
      const code=faces[i+3];
      const id=(code-Math.floor(code))*256;
      if(id===1)stone++;else if(id===3)sand++;else assert.fail("Unbekannter Stoff "+id);
      for(const field of [0,1,2,4,5]) assert(Number.isInteger(faces[i+field]*8));
      maxY=Math.max(maxY,faces[i+1]);
      steps++;
    }
  }
  for(let i=0;i<512;i++){
    const p=(i+.5)/8;
    for(const [a,b,x,z] of [[-.0625,p,.0625,p],[64.0625,p,63.9375,p],[p,-.0625,p,.0625],[p,64.0625,p,63.9375]]){
      maximumSeam=Math.max(maximumSeam,Math.abs(terrain.surface(a,b)-terrain.surface(x,z)));
    }
  }
  assert(maximumSeam<=.125);
  assert(stone>0 && sand>0 && maxY>=20);
  runs.push({seed,loaded,core,exterior:hash.digest("hex"),maximumSeam,maxY,faces:steps,stone,sand});
}
assert.equal(new Set(runs.map(r=>r.core)).size,1);
assert.notEqual(runs[0].exterior,runs[1].exterior);
assert.equal(runs[0].exterior,runs[2].exterior);
console.log(JSON.stringify({host:JSON.parse(process.env.HESTIA_WELT_HOST),runs},null,2));
