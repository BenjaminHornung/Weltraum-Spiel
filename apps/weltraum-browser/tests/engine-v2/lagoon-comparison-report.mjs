import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import path from "node:path";

const require=createRequire(import.meta.url);
const {PNG}=require(path.join(path.dirname(require.resolve("playwright-core/package.json")),"lib/utilsBundle.js"));
const [before,after]=process.argv.slice(2);
assert(before && after,"lagoon-comparison-report.mjs BASISORDNER ERGEBNISORDNER");
const load=async dir=>JSON.parse(await readFile(path.join(dir,"messung.json"),"utf8"));
const [a,b]=await Promise.all([load(before),load(after)]);
for(const key of ["poses","seed","waterTime","warmup","settle","samplesPerView","browser","harness"])
  assert.deepEqual(a[key],b[key],key);
assert.equal(a.status,"PASS");assert.equal(b.status,"PASS");
assert.equal(a.cases.length,4);assert.equal(b.cases.length,4);
const rows=[];
for(const src of a.cases){
  const dst=b.cases.find(c=>c.width===src.width && c.height===src.height && c.quality===src.quality);
  assert.deepEqual(src.adapter,dst?.adapter);
  for(const name of Object.keys(a.poses)){
    const l=src.views[name],r=dst.views[name];
    const row={view:name,width:src.width,height:src.height,quality:src.quality,
      p95Before:l.p95.frameMs,p95After:r.p95.frameMs,deltaMs:r.p95.frameMs-l.p95.frameMs,
      maxBefore:l.max.frameMs,maxAfter:r.max.frameMs};
    if(src.width===1920){
      const read=async(dir,file)=>PNG.sync.read(await readFile(path.join(dir,file)));
      const [old,now,oldMask,newMask]=await Promise.all([
        read(before,l.image),read(after,r.image),read(before,l.image.replace(".png","-maske.png")),read(after,r.image.replace(".png","-maske.png"))]);
      const diff={changed:0,unchangedSoilChanged:0,unchangedPlantChanged:0,unchangedOtherChanged:0,maskTransitions:0,maxChannel:0};
      for(let i=0;i<old.data.length;i+=4){
        const sameMask=oldMask.data.readUInt32LE(i)===newMask.data.readUInt32LE(i);
        if(!sameMask)diff.maskTransitions++;
        if(old.data.readUInt32LE(i)===now.data.readUInt32LE(i))continue;
        diff.changed++;
        if(sameMask){
          if(oldMask.data[i]===235)diff.unchangedSoilChanged++;
          else if(oldMask.data[i+1]===200)diff.unchangedPlantChanged++;
          else diff.unchangedOtherChanged++;
        }
        for(let c=0;c<4;c++)diff.maxChannel=Math.max(diff.maxChannel,Math.abs(old.data[i+c]-now.data[i+c]));
      }
      row.pixels=diff;
    }
    rows.push(row);
  }
}
console.log(JSON.stringify(rows,null,2));
