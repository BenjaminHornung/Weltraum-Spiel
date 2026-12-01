import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { buildCityMesh } from "../../../src/engine-v2/stadtblock/stadtblock.ts";

// Different materials and groups touch along all three axes. Every exposed
// unit face must belong to its own filled cell, including over a gap in an X run.
const rows = [
  [0,0,0,3,1,1], [0,0,3,1,2,2], [1,0,1,2,3,3],
  [0,1,0,1,4,4], [0,1,2,2,5,5], [1,1,1,2,6,6],
];
const bytes = Buffer.alloc(24 + rows.length * 11);
bytes.write("HCIT");
[1,4,2,2,8].forEach((value,i) => bytes.writeUInt16LE(value,4+2*i));
bytes.writeUInt32LE(rows.length,20);
const cells = new Map();
for (const [i, values] of rows.entries()) {
  const [y,z,x,n,group,material] = values;
  for (let j = 0; j < 5; j++) bytes.writeUInt16LE(values[j],24+11*i+2*j);
  bytes[34+11*i] = material;
  for (let xx = x; xx < x+n; xx++) cells.set([xx,y,z].join(),[material,group]);
}
const expected = [];
for (const [key, owner] of cells) {
  const cell = key.split(",").map(Number);
  for (let side = 0; side < 6; side++) {
    const axis = side >> 1, neighbor = [...cell], plane = [...cell];
    neighbor[axis] += side & 1 ? 1 : -1;
    plane[axis] += side & 1;
    if (!cells.has(neighbor.join())) expected.push([...plane, side, ...owner].join());
  }
}
const position = [20,1,-2];
const mesh = buildCityMesh(bytes.buffer, position, true);
const casterCells = new Set();
for (const { coordinates, bits } of mesh.lightBlocks) {
  for (let i=0; i<4096; i++) if (bits[i>>3] & (1<<(i&7))) {
    const world = [(i&15),(i>>4)&15,i>>8].map((v,a)=>v+16*coordinates[a]-position[a]*8);
    casterCells.add(world.join());
  }
}
assert.deepEqual(casterCells,new Set(cells.keys()));
const observed = [];
for (const { materialId, faces, groupIds } of mesh.batches) {
  assert.equal(faces.length,groupIds.length*6);
  for (let q = 0; q < groupIds.length; q++) {
    const [x,y,z,side,w,h] = faces.subarray(q*6,q*6+6);
    for (let v=0; v<h*8; v++) for (let u=0; u<w*8; u++) {
      const p=[x,y,z].map((c,i)=>(c-position[i])*8);
      p[((side>>1)+1)%3]+=u;
      p[((side>>1)+2)%3]+=v;
      observed.push([...p,side,materialId,groupIds[q]].join());
    }
  }
}
assert.deepEqual(observed.sort(),expected.sort());
assert.throws(()=>buildCityMesh(bytes.buffer.slice(0,-1)),/payload/);

const root = new URL("../../../src/engine-v2/city/",import.meta.url);
const asset = await readFile(new URL("city-block.bin",root));
const info = JSON.parse(await readFile(new URL("city-block.json",root)));
assert.equal(createHash("sha256").update(asset).digest("hex"),info.gameDataSha256);
const complete = buildCityMesh(asset.buffer.slice(asset.byteOffset,asset.byteOffset+asset.byteLength),[0,0,0],true);
const popcount = Uint8Array.from({ length:256 },(_,v)=>v.toString(2).replaceAll("0","").length);
const lightCells = complete.lightBlocks.reduce((sum,block)=>sum+block.bits.reduce((n,b)=>n+popcount[b],0),0);
assert.equal(lightCells,info.occupiedVoxels);
const pile = JSON.parse(await readFile(new URL("container-stack.json",root)));
const standalone = await readFile(new URL("container-stack.bin",root));
assert.equal(createHash("sha256").update(standalone).digest("hex"),pile.gameDataSha256);
const excluded = new Set(Object.values(pile.cityPlacement.groupMap));
const without = buildCityMesh(asset.buffer.slice(asset.byteOffset,asset.byteOffset+asset.byteLength),[0,0,0],true,excluded);
assert(without.batches.every(b=>b.groupIds.every(id=>!excluded.has(id))));
const keptLights=new Map(without.lightBlocks.map(block=>[block.key,block.bits]));
const [ox,oy,oz]=pile.cityPlacement.originCells;
const expectedRemovals=new Map();
const foot=new Set();
function visit(buffer,cb) {
  for(let i=24;i<buffer.length;i+=11) {
    const [y,z,x,n,g]=[0,2,4,6,8].map(j=>buffer.readUInt16LE(i+j));
    cb(x,y,z,n,g,buffer[i+10]);
  }
}
visit(standalone,(x,y,z,n,g,m)=>{
  for(let j=0;j<n;j++){
    expectedRemovals.set([ox+x+j,oy+y,oz+z].join(),[pile.cityPlacement.groupMap[g],m].join());
    if(y===0) foot.add([ox+x+j,oz+z].join());
  }
});
let verified=0, supported=0;
visit(asset,(x,y,z,n,g,m)=>{
  for(let j=0;j<n;j++){
    const cx=x+j, key=[cx>>4,y>>4,z>>4].join(), bit=(cx&15)+16*((y&15)+16*(z&15));
    const bits=keptLights.get(key), lit=Boolean(bits && (bits[bit>>3]&(1<<(bit&7))));
    assert.equal(lit,!excluded.has(g));
    if(excluded.has(g)){
      assert.equal(expectedRemovals.get([cx,y,z].join()),[g,m].join());
      verified++;
    }
    if(y===oy-1 && foot.has([cx,z].join())){assert.equal(g,pile.cityPlacement.foundationGroup);supported++;}
  }
});
assert.equal(verified,expectedRemovals.size);
assert.equal(verified,74240);
assert.equal(supported,3840);
assert.equal(supported,foot.size);
assert.equal(without.lightBlocks.reduce((sum,b)=>sum+b.bits.reduce((n,v)=>n+popcount[v],0),0),lightCells-verified);
console.log(JSON.stringify({verifiedP03Cells:verified,floorContacts:supported,staticCells:lightCells-verified}));
assert.deepEqual(complete.dimensionsCells,[512,128,512]);
assert.equal(complete.cellMeters,.125);
assert.deepEqual(complete.batches.map(b=>[b.materialId,b.rgb]),info.materials.map(m=>[m.id,m.rgb]));
let quads=0, area=0;
const visibleGroups=new Set();
for (const batch of complete.batches) {
  for (const [i,group] of batch.groupIds.entries()) {
    visibleGroups.add(group);
    area+=batch.faces[i*6+4]*batch.faces[i*6+5];
  }
  quads+=batch.groupIds.length;
}
console.log(JSON.stringify({referenceFixtureFaces:observed.length,quads,exposedSquareMeters:area,visibleGroups:visibleGroups.size,lightCells}));
