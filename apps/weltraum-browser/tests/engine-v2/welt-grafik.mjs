import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { createServer } from "vite";
import { chromium } from "@playwright/test";

const out=process.argv[2];
const host=JSON.parse(process.env.HESTIA_WELT_HOST);
await mkdir(out,{recursive:true});
const server=await createServer({server:{host:"127.0.0.1",port:0,watch:null,hmr:false},
  cacheDir:"node_modules/.vite-welt-test",optimizeDeps:{noDiscovery:true,include:["three"]}});
let browser;
try {
  await server.listen();
  const {lightBrickMask}=await server.ssrLoadModule("/src/engine-v2/voxelLighting.ts");
  const bits=new Uint8Array(512);
  assert.equal(lightBrickMask(bits),0);
  for(let i=0;i<4096;i++){
    const x=i%16,y=Math.floor(i/16)%16,z=Math.floor(i/256);
    bits[i>>3]=1<<(i%8);
    const region=(x>=8?1:0)+2*Math.floor(y/2)+(z>=8?16:0);
    assert.equal(lightBrickMask(bits),2**region,"Übersehene Zelle "+i);
    bits[i>>3]=0;
  }
  assert.equal(lightBrickMask(bits.fill(255)),4294967295);
  const {qualityFromProbe}=await server.ssrLoadModule("/src/engine-v2/lagoonQuality.ts");
  assert.deepEqual([NaN,0,Infinity,9,5,2].map(qualityFromProbe),[1,1,1,1,2,3]);
  const {AirView}=await server.ssrLoadModule("/src/engine-v2/umwelt/airView.ts");
  for(const smoke of [true,false])for(const dust of [true,false]){
    const view=new AirView(true,smoke,dust);
    view.update(9800,undefined,Uint32Array.of(0,0x563412),[3,3,7]);
    assert.deepEqual(Array.from(view.field.slice(1,4)),[smoke?18:0,dust?52:0,86]);
  }
  const port=server.httpServer.address().port;
  const variants=[];
  browser=await chromium.launch({channel:"chrome",headless:false,
    args:["--enable-webgpu-developer-features","--start-maximized"]});
  const off=["nebel","rauch","staub","wasser","lichtmuster","spiegelung","wellen","schaum",
    "stroemung","himmel","wolken","naesse","schnee","niederschlag","blitz","pflanzenwind"];
  for (const [q,switches] of [["1",[]],["2",[]],["3",[]],["auto",[]],["1",off],["2",off.filter(s=>s!=="wasser")]]){
    const page=await browser.newPage({viewport:{width:1280,height:720},deviceScaleFactor:1});
    const errors=[];
    page.on("pageerror",error=>errors.push(error.message));
    const query=new URLSearchParams({engineV2:"lagune-zielbild",umwelt:"1",wetter:"regen",uhr:"10.4",
      measure:"1",qualitaet:q,simd:"1",kernThreads:"0"});
    for(const key of switches)query.set(key,"0");
    await page.goto("http://127.0.0.1:"+port+"/?"+query);
    await page.bringToFront();
    await page.waitForFunction(()=>window.__engineV2?.fatal || window.__engineV2?.umwelt?.length>=601,null,{timeout:150000});
    const result=await page.evaluate(()=>{
      const {fatal,quality,umwelt,lagoon,core,adapter,frames}=window.__engineV2;
      if(fatal)throw Error(fatal);
      return {quality,checksum:umwelt[600].checksum,core,adapter,frames:frames.length,
        gpuBytes:lagoon.gpuBytes,visibility:document.visibilityState};
    });
    assert.deepEqual(errors,[]);
    assert(result.frames>0 && result.gpuBytes>0 && result.checksum && result.visibility==="visible");
    assert.equal(result.quality.effective,q==="auto"?
      qualityFromProbe(result.quality.probeGpuMs.length===5?Math.max(...result.quality.probeGpuMs):Infinity):Number(q));
    const shot="stufe-"+q+(switches.length?"-aus":"")+".jpg";
    await page.screenshot({path:out+"/"+shot,quality:90});
    await page.close();
    variants.push({query:query.toString(),shot,...result});
    console.log(shot,result.quality.effective,result.gpuBytes,result.checksum);
    await writeFile(out+"/vergleich.json",JSON.stringify({host,chrome:browser.version(),maskCases:4098,variants},null,2));
  }
  assert.equal(new Set(variants.map(v=>v.checksum)).size,1,"Die Grafikstufe verändert die Umwelt");
} finally {
  await browser?.close();
  await server.close();
}
