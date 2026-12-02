import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "@playwright/test";
import { createServer } from "vite";

const app = fileURLToPath(new URL("../../", import.meta.url));
const [tag, source, lock] = process.argv.slice(2);
assert(/^[a-z0-9][a-z0-9-]+$/.test(tag) && path.isAbsolute(source) && path.isAbsolute(lock),
  "lagoon-comparison.mjs LAUFNAME ABSOLUTER_APP_PFAD ABSOLUTE_MESSSPERRE");
const out = process.env.HESTIA_LAGOON_OUT
  ? path.resolve(process.env.HESTIA_LAGOON_OUT)
  : path.resolve(app, "../../docs/hestia/engine-v2/phase-3/3.2/vergleich", tag);
const require = createRequire(import.meta.url);
const { PNG } = require(path.join(path.dirname(require.resolve("playwright-core/package.json")), "lib/utilsBundle.js"));
const sha = data => createHash("sha256").update(data).digest("hex");
const poses = { start:null, vordergrund:{eye:[10,8.5,1], target:[12,4.2,16]}, ferne:{eye:[25,9.5,38],target:[129,43,580]} };
const log = { source, head:execFileSync("git",["rev-parse","HEAD"],{cwd:source,encoding:"utf8"}).trim(),
  poses, seed:17845293, waterTime:12, warmup:12, settle:7, samplesPerView:100, hash:{}, cases:[], started:new Date().toISOString() };
await mkdir(path.dirname(out),{recursive:true});
await mkdir(out);
const save = () => writeFile(path.join(out,"messung.json"),JSON.stringify(log,null,2));
let browser, server, guard, guardError;

async function setup({width,height,quality,seed,waterTime}) {
  const {createRenderer}=await import("/src/engine-v2/renderer.ts");
  const {initialView}=await import("/src/engine-v2/camera.ts");
  const {TerrainProjection}=await import("/src/engine-v2/terrain.ts");
  const {groundColors}=await import("/tests/engine-v2/bodenfarben.mjs");
  const canvas=document.querySelector("canvas");
  canvas.style.width=width+"px";
  canvas.style.height=height+"px";
  let device, fatal;
  const configure=GPUCanvasContext.prototype.configure;
  GPUCanvasContext.prototype.configure=function(desc) {
    device=desc.device;
    return configure.call(this,{...desc,usage:(desc.usage??GPUTextureUsage.RENDER_ATTACHMENT)|GPUTextureUsage.COPY_SRC});
  };
  const renderer=await createRenderer(canvas,true,message=>{fatal=message},"high-performance",false,{quality,queueLimit:1},seed);
  const worker=new Worker("/src/engine-v2/simulation.worker.ts",{type:"module"});
  try {
    const changes=await new Promise((resolve,reject)=>{
      const timer=setTimeout(()=>reject(Error("Kernstart überschreitet 45 Sekunden")),45000);
      worker.onerror=e=>{clearTimeout(timer);reject(Error(e.message));};
      worker.onmessage=({data})=>{
        if(data.type==="ready"){clearTimeout(timer);resolve(data.changes);}
        if(data.type==="error"){clearTimeout(timer);reject(Error(data.message));}
      };
      worker.postMessage({type:"start",terrain:"lagune",seed,haufenCount:200,measure:false,wasmUrl:location.origin+"/engine-v2/simd/hestia_core.js"});
    });
    const projection=new TerrainProjection();
    projection.apply(changes);
    renderer.updateTerrain(projection);
  } finally {worker.terminate();}
  let view=initialView("lagune");
  window.setView=pose=>{
    view=initialView("lagune");
    if(!pose)return;
    view.eye.fromArray(pose.eye);
    view.forward.fromArray(pose.target).sub(view.eye).normalize();
    view.right.crossVectors(view.forward,view.up.set(0,1,0)).normalize();
    view.up.crossVectors(view.right,view.forward);
  };
  window.draw=async(inspect=false)=>{
    await new Promise(resolve=>requestAnimationFrame(resolve));
    const {done,gpu}=renderer.render(view,{waterTime,inspect,exportLandMask:inspect});
    let staging, bgra;
    const pitch=Math.ceil(width*4/256)*256;
    if(inspect){
      const texture=canvas.getContext("webgpu").getCurrentTexture();
      if(!["bgra8unorm","rgba8unorm"].includes(texture.format))throw Error(texture.format);
      bgra=texture.format==="bgra8unorm";
      staging=device.createBuffer({size:pitch*height,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ});
      const encoder=device.createCommandEncoder();
      encoder.copyTextureToBuffer({texture},{buffer:staging,bytesPerRow:pitch},[width,height]);
      device.queue.submit([encoder.finish()]);
    }
    const [,timing]=await Promise.all([done,gpu]);
    if(fatal || !timing?.frameMs || canvas.width!==width || canvas.height!==height)throw Error(fatal??"Ungültiges GPU-Bild");
    if(!inspect)return timing;
    await staging.mapAsync(GPUMapMode.READ);
    const bytes=new Uint8Array(staging.getMappedRange()), photo=new ImageData(width,height);
    for(let y=0;y<height;y++)photo.data.set(bytes.subarray(y*pitch,y*pitch+width*4),y*width*4);
    staging.unmap();staging.destroy();
    if(bgra)for(let i=0;i<photo.data.length;i+=4){
      const b=photo.data[i];photo.data[i]=photo.data[i+2];photo.data[i+2]=b;
    }
    const until=performance.now()+10000;
    while(!renderer.lagoonStats().plantVisibility?.landMask || renderer.lagoonStats().plantVisibility===window.previousVisibility){
      if(performance.now()>until)throw Error("Landmaske fehlt");
      await new Promise(resolve=>setTimeout(resolve,10));
    }
    const visibility=renderer.lagoonStats().plantVisibility;
    window.previousVisibility=visibility;
    const colors=await groundColors(photo,visibility.landMask);
    const raster=new OffscreenCanvas(width,height);
    raster.getContext("2d").putImageData(photo,0,0);
    const png=new Uint8Array(await (await raster.convertToBlob()).arrayBuffer()).toBase64();
    const {landMask,...visible}=visibility;
    return {png,colors,visible};
  };
  window.sample=async count=>{
    const samples=[];
    for(let i=0;i<count;i++)samples.push(await window.draw());
    return samples;
  };
  return {adapter:renderer.adapterInfo,stride:renderer.lagoonStats().lightStride};
}

try {
  guard=spawn("powershell.exe",["-NoProfile","-NonInteractive","-File",path.join(app,"tests/engine-v2/host.ps1"),
    "-RunnerPid",String(process.pid),"-MainsLock",lock],{windowsHide:true});
  const ready=new Promise((resolve,reject)=>{
    let output="";
    guard.stdout.on("data",chunk=>{output+=chunk;if(/^AC\s*$/m.test(output))resolve();if(/^OFF\s*$/m.test(output))guardError=Error("Netzbetrieb unterbrochen");});
    guard.once("error",reject);
    guard.once("exit",code=>{guardError=Error("Messsperre beendet: "+code);reject(guardError);});
  });
  await ready;
  for(const file of ["public/engine-v2/simd/hestia_core_bg.wasm","src/engine-v2/renderer.ts","src/engine-v2/lagoonShaders.ts","src/engine-v2/shaders.ts"])
    log.hash[file]=sha(await readFile(path.join(source,file)));
  log.harness=sha(await readFile(fileURLToPath(import.meta.url)));
  server=await createServer({root:source,configFile:false,cacheDir:path.join(app,"node_modules/.vite-comparison"),
    optimizeDeps:{noDiscovery:true,include:["three"]},server:{host:"127.0.0.1",port:0,hmr:false,watch:null},
    plugins:[{name:"covered-comparison",configureServer(vite){vite.middlewares.use("/covered-comparison",(_req,res)=>{
      res.setHeader("Content-Type","text/html");
      res.end('<!doctype html><meta name="color-scheme" content="dark"><style>html,body{background:#17191b;margin:0;overflow:hidden}canvas{position:absolute;left:-5000px;visibility:hidden}aside{position:fixed;inset:0;background:#17191b}</style><canvas></canvas><aside></aside>');
    });}}]});
  await server.listen();
  browser=await chromium.launch({channel:"chrome",headless:false,args:["--enable-webgpu-developer-features","--force-high-performance-gpu","--force-dark-mode","--force-device-scale-factor=1","--start-maximized"]});
  log.browser=browser.version();
  for(const [width,height] of [[1920,1080],[3840,2160]])for(const quality of [2,3]){
    const item={width,height,quality,views:{}};
    log.cases.push(item);
    const page=await browser.newPage({viewport:{width:1280,height:720},deviceScaleFactor:1});
    try {
      await page.goto("http://127.0.0.1:"+server.httpServer.address().port+"/covered-comparison");
      async function cover(){
        const png=await page.screenshot(),pixels=PNG.sync.read(png).data;
        for(let i=0;i<pixels.length;i+=4)assert.equal(pixels.readUInt32LE(i),0xff1b1917);
        return sha(pixels);
      }
      item.coverBefore=await cover();
      Object.assign(item,await page.evaluate(setup,{width,height,quality,seed:log.seed,waterTime:log.waterTime}));
      assert.equal(item.adapter.device.toLowerCase(),"0x744c");assert.equal(item.adapter.isFallbackAdapter,false);
      assert.equal(item.adapter.timestampQuery,true);assert.equal(item.stride,quality===2?2:1);
      await page.evaluate(count=>window.sample(count),log.warmup);
      for(const [name,pose] of Object.entries(poses)){
        if(guardError)throw guardError;
        await page.evaluate(view=>window.setView(view),pose);
        await page.evaluate(count=>window.sample(count),log.settle-1);
        const result={};
        if(width===1920){
          const {png,colors,visible}=await page.evaluate(()=>window.draw(true));
          assert(visible.complete && colors.soilPixels>0 && colors.plantPixels>0);
          const image=Buffer.from(png,"base64"), filename=name+"-stufe-"+quality;
          result.rgba=sha(PNG.sync.read(image).data);result.image=filename+".png";
          await writeFile(path.join(out,result.image),image);
          const {maskPng,...metrics}=colors;result.colors=metrics;result.visibility=visible;
          await writeFile(path.join(out,filename+"-maske.png"),Buffer.from(maskPng,"base64"));
        }else await page.evaluate(()=>window.draw());
        result.samples=await page.evaluate(count=>window.sample(count),log.samplesPerView);
        result.p95={};result.max={};
        for(const field of ["frameMs","rasterMs","plantsMs","resolveMs","halfLightMs","composeMs","waterMs"]){
          const values=result.samples.map(sample=>sample[field]).sort((a,b)=>a-b);
          assert(values.every(v=>Number.isFinite(v)&&v>=0));
          result.p95[field]=values[Math.ceil(.95*values.length)-1];result.max[field]=values.at(-1);
        }
        item.views[name]=result;
        await save();
        console.log(width,height,quality,name,result.p95.frameMs);
      }
      item.coverAfter=await cover();assert.equal(item.coverBefore,item.coverAfter);
    } finally {await page.close();}
  }
  if(guardError)throw guardError;
  log.status="PASS";
}catch(error){log.status="FAIL";log.error=String(error);throw error;}
finally{await browser?.close();await server?.close();guard?.kill();log.ended=new Date().toISOString();await save();}
