import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "@playwright/test";
import { createServer } from "vite";

const require = createRequire(import.meta.url);
const { PNG } = require(path.join(path.dirname(require.resolve("playwright-core/package.json")), "lib/utilsBundle.js"));
const [, , tag, level = "2", control = "normal"] = process.argv;
assert(/^[a-z0-9][a-z0-9-]{2,50}$/.test(tag ?? "") && ["1","2","3"].includes(level), "Aufruf: temporal-rock.mjs LAUFNAME STUFE");
assert(["normal","phase0","water","mrt","fault","fault-bypass","spots","spots-check","clear-a","clear-b","clear-a32","clear-b32"].includes(control));
const app = fileURLToPath(new URL("../../", import.meta.url));
const out = path.resolve(app, "../../docs/hestia/engine-v2/integration-1/flimmern", tag);
await mkdir(path.dirname(out), { recursive: true });
await mkdir(out);
const seed = 17845293, cell = [95,38,335], waterTime = 12;
const clip = { x: 753, y: 349, width: 615, height: 399 };
// Rectangles in source-screen pixels, localized against the reported screenshot.
const zones = { crop: [753,349,615,399], vegetation: [770,438,360,54], rock: [888,510,330,92],
  hole: [906,547,145,73], shore: [1073,616,140,38], water: [1120,700,140,28] };
const log = { seed, cell, level: Number(level), control, waterTime, clip, zones, series: [], status: "RUNNING" };
const sha = data => createHash("sha256").update(data).digest("hex");
let browser, server, page, coverBefore;
function compare(a,b) {
  const result = {};
  for (const [name,[x,y,w,h]] of Object.entries(zones)) {
    let changed = 0, above8 = 0, max = 0, peak = null;
    for (let yy = y; yy < y+h; yy++) for (let xx = x; xx < x+w; xx++) {
      const i = 4*((yy-clip.y)*clip.width+xx-clip.x);
      let d = 0;
      for (let c=0;c<4;c++) d=Math.max(d, Math.abs(a[i+c]-b[i+c]));
      if (d) changed++;
      if (d>=8) above8++;
      if (d>max) { max=d; peak=[xx,yy]; }
    }
    result[name]={changed,above8,max,peak};
  }
  return result;
}
try {
  const wasm = await readFile(path.join(app,"public/engine-v2/simd/hestia_core_bg.wasm"));
  log.wasmSha256 = sha(wasm);
  log.sourceHashes = {};
  for (const name of ["renderer.ts","shaders.ts","lagoonShaders.ts","simulation.worker.ts"]) {
    log.sourceHashes[name]=sha(await readFile(path.join(app,"src/engine-v2",name)));
  }
  log.harnessSha256=sha(await readFile(fileURLToPath(import.meta.url)));
  if(control.startsWith("fault")||control.startsWith("spots")||control==="water"||control==="mrt"){
    log.faultHarnessSha256=sha(await readFile(new URL("./position-fault.mjs",import.meta.url)));
  }
  if(control.startsWith("clear-")){
    log.clearHarnessSha256=sha(await readFile(new URL("./position-clear-probe.mjs",import.meta.url)));
    log.clearWarmups=[];
  }
  server = await createServer({ root: app, configFile: false, cacheDir: "node_modules/.vite-temporal-rock",
    optimizeDeps: { noDiscovery: true, include: ["three"] }, server: { host: "127.0.0.1", port: 0, hmr:false,watch:null },
    plugins: [{ name:"temporal-rock-test", configureServer(vite) {
      vite.middlewares.use("/temporal-rock", (_req,res) => {
        res.setHeader("Content-Type","text/html");
        res.end('<!doctype html><meta charset="utf-8"><meta name="color-scheme" content="dark"><style>html,body{margin:0;background:#17191b;overflow:hidden}canvas{display:block;position:absolute;left:-4000px;visibility:hidden;width:1920px;height:1080px}aside{position:fixed;inset:0;background:#17191b}</style><canvas></canvas><aside></aside>');
      });
    } }] });
  await server.listen();
  browser = await chromium.launch({ channel: "chrome", headless: false, args: ["--enable-webgpu-developer-features",
    "--force-high-performance-gpu", "--force-device-scale-factor=1", "--force-dark-mode", "--start-maximized"] });
  page = await browser.newPage({ viewport:{ width:1920,height:1080 }, deviceScaleFactor:1 });
  await page.bringToFront();
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/temporal-rock`);
  log.browser = browser.version();
  const coverPng=await page.screenshot();
  await writeFile(path.join(out,"deckbild.png"),coverPng);
  coverBefore = PNG.sync.read(coverPng).data;
  for(let i=0;i<coverBefore.length;i+=4) assert.deepEqual(coverBefore.readUInt32LE(i),0xff1b1917);
  log.coverBefore=sha(coverBefore);
  log.setup = await page.evaluate(async ({seed,cell,waterTime,quality,control,clip}) => {
    const {createRenderer} = await import("/src/engine-v2/renderer.ts");
    const {initialView} = await import("/src/engine-v2/camera.ts");
    const {TerrainProjection} = await import("/src/engine-v2/terrain.ts");
    const waterProbe=control==="water"||control==="mrt";
    const faultProbe=control.startsWith("fault")||control.startsWith("spots");
    const faultModule=waterProbe||faultProbe?await import("/tests/engine-v2/position-fault.mjs"):undefined;
    const faults=faultProbe?faultModule.installPositionFaults(control==="fault-bypass"):undefined;
    const canvas = document.querySelector("canvas");
    let fatal, device, attachments, phase, history,previousLight,currentLight,preWaterRead,collectWater=false;
    let prePlantReads,depthTexture,depthPipeline,lastUsedSet,nextSet=0,oldAttachments,groupMatches;
    const setIds=new WeakMap();
    const waterBand={x:1152,y:752,width:768,height:264};
    const watchPoints=[[1328,890],[1329,890],[1262,793],[1263,793],[1306,833],[1307,833],[1596,937],[1597,937],
      [1266,779],[1267,779],[1446,844],[1447,844],[1862,922],[1863,922]];
    const views = new WeakMap();
    let canonicalPosition;
    const configure = GPUCanvasContext.prototype.configure;
    GPUCanvasContext.prototype.configure=function(desc) {
      device=desc.device;
      return configure.call(this,{...desc,usage:(desc.usage??GPUTextureUsage.RENDER_ATTACHMENT)|GPUTextureUsage.COPY_SRC});
    };
    const createTexture=GPUDevice.prototype.createTexture;
    GPUDevice.prototype.createTexture=function(desc) {
      const linearScene=desc.label==="Scene linear RGB";
      const fullSizeNormals=!linearScene && desc.format==="rgba16float" && desc.size[0]===1920 && desc.size[1]===1080;
      if(fullSizeNormals || (waterProbe && (desc.format==="r32uint" || linearScene))) {
        desc={...desc,usage:desc.usage|GPUTextureUsage.COPY_SRC};
      }
      return createTexture.call(this,desc);
    };
    const view=GPUTexture.prototype.createView;
    GPUTexture.prototype.createView=function(...args) {
      const result=view.apply(this,args);views.set(result,this);return result;
    };
    const pass=GPUCommandEncoder.prototype.beginRenderPass;
    GPUCommandEncoder.prototype.beginRenderPass=function(desc) {
      if(desc.label==="Lagoon plants") {
        attachments=desc.colorAttachments.slice(0,2).map(a=>views.get(a.view));
        if(!setIds.has(attachments[1]))setIds.set(attachments[1],nextSet++);
        lastUsedSet=setIds.get(attachments[1]);
        if(control==="mrt" && collectWater){
          const {x,y,width,height}=waterBand;
          depthTexture=views.get(desc.depthStencilAttachment.view);
          prePlantReads=[...attachments.map((t,i)=>readTexture(this,t,x,y,width,height,i===0?16:8)),readDepth(this,depthTexture)];
          desc={...desc,depthStencilAttachment:{...desc.depthStencilAttachment,depthStoreOp:"store"}};
        }
      }
      if(collectWater && desc.label==="Lagoon water"){
        const {x,y,width,height}=waterBand;
        const target=views.get(desc.colorAttachments[0].view);
        if(target?.format!=="rgba16float")throw Error("Pre-Water erwartet rgba16float, erhalten: "+target?.format);
        preWaterRead=readTexture(this,target,x,y,width,height,8);
      }
      return pass.call(this,desc);
    };
    {
      const make=GPUDevice.prototype.createBindGroup,binding=GPURenderPassEncoder.prototype.setBindGroup,lightGroups=new WeakMap();
      GPUDevice.prototype.createBindGroup=function(desc){
        const group=make.call(this,desc),r=Object.fromEntries(desc.entries.map(e=>[e.binding,views.get(e.resource)]));
        if(r[1]?.format==="rgba32float"&&r[2]?.format==="rgba16float"&&r[3]?.format==="r32uint"&&r[8]){
          lightGroups.set(group,{previous:r[8].width!==1,texture:r[3],inputs:[r[1],r[2]],old:[r[8],r[9]]});
        }
        return group;
      };
      GPURenderPassEncoder.prototype.setBindGroup=function(index,group,...rest){
        const light=lightGroups.get(group);
        if(light?.previous){previousLight=light.texture;oldAttachments=light.old;}
        else if(light){currentLight=light.texture;canonicalPosition=light.inputs[0];groupMatches=light.inputs[1]===attachments[1];}
        return binding.call(this,index,group,...rest);
      };
    }
    const write=GPUQueue.prototype.writeBuffer;
    GPUQueue.prototype.writeBuffer=function(target,offset,data,...rest) {
      if(data instanceof Float32Array && data.length===28 && data[16]===1920 && data[17]===1080) {
        if(control==="phase0") { data=data.slice();data[24]=0; }
        phase=data[24];history=data[25];
        if(data[3]!==waterTime) throw Error("Abweichende Wasserzeit");
      }
      return write.call(this,target,offset,data,...rest);
    };
    const clearProbe=control.startsWith("clear-")?(await import("/tests/engine-v2/position-clear-probe.mjs"))
      .installPositionClearProbe(control.startsWith("clear-b")?"copy":"clear"):undefined;
    const renderer = await createRenderer(canvas,true,e=>{fatal=e;}, "high-performance", false, {quality,queueLimit:1}, seed);
    const projection = new TerrainProjection();
    const worker = new Worker("/src/engine-v2/simulation.worker.ts",{type:"module"});
    let step = 0, updates = 0, blast, report;
    function exchange(command) {
      return new Promise((resolve,reject)=>{
        const timer = setTimeout(()=>reject(Error("Worker-Antwort fehlt")),30000);
        worker.onerror = e=>{clearTimeout(timer);reject(Error(e.message));};
        worker.onmessage = ({data})=>{
          clearTimeout(timer);
          if (data.type==="error") return reject(Error(data.message));
          projection.apply(data.changes);
          if(data.changes.bodyIds.length || data.changes.removedIds.length) renderer.updateBodies(data.changes);
          if(data.type==="step") {
            step=data.report.step; report=data.report;
            renderer.updatePoses(data.states);
            if(data.edits.includes("sphere")) blast={step,removedCells:report.removedCells};
          }
          updates++;
          resolve();
        };
        worker.postMessage(command);
      });
    }
    await exchange({type:"start",terrain:"lagune",seed,haufenCount:200,measure:true,manualSteps:true,
      wasmUrl:new URL("/engine-v2/simd/hestia_core.js",location.href).href});
    renderer.updateTerrain(projection);
    window.advanceBlast = async ()=>{
      worker.postMessage({type:"edit",kind:"sphere",cell});
      while(step<180) await exchange({type:"advance-step"});
      renderer.updateTerrain(projection);
      worker.terminate();
      return {step,updates,blast,activeBodies:report.activeBodies,movingBodies:report.movingBodies,particles:report.particles};
    };
    const fullHistory=new Map();
    let lastImage,priorGeometry=[],waterHistory=new Map();
    window.resetCapture=()=>{fullHistory.clear();lastImage=undefined;priorGeometry=[];waterHistory.clear();};
    function readTexture(encoder,texture,x,y,width,height,bpp) {
      const pitch=Math.ceil(width*bpp/256)*256;
      const buffer=device.createBuffer({size:pitch*height,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ});
      encoder.copyTextureToBuffer({texture,origin:[x,y]},{buffer,bytesPerRow:pitch},[width,height]);
      return async ()=>{
        await buffer.mapAsync(GPUMapMode.READ);
        const padded=new Uint8Array(buffer.getMappedRange()),bytes=new Uint8Array(width*height*bpp);
        for(let row=0;row<height;row++)bytes.set(padded.subarray(row*pitch,row*pitch+width*bpp),row*width*bpp);
        buffer.unmap();buffer.destroy();return bytes;
      };
    }
    function readDepth(encoder,texture){
      const {x,y,width,height}=waterBand;
      if(!depthPipeline){
        const code=`@group(0) @binding(0) var depths:texture_depth_2d;
          @group(0) @binding(1) var<storage,read_write> output:array<f32>;
          @compute @workgroup_size(8,8) fn main(@builtin(global_invocation_id) id:vec3u){
            if(id.x<${width}u&&id.y<${height}u){
              output[id.y*${width}u+id.x]=textureLoad(depths,vec2i(id.xy)+vec2i(${x},${y}),0);
            }
          }`;
        depthPipeline=device.createComputePipeline({layout:"auto",compute:{module:device.createShaderModule({code}),entryPoint:"main"}});
      }
      const size=width*height*4, storage=device.createBuffer({size,usage:GPUBufferUsage.STORAGE|GPUBufferUsage.COPY_SRC});
      const copy=device.createBuffer({size,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ});
      const compute=encoder.beginComputePass();compute.setPipeline(depthPipeline);
      compute.setBindGroup(0,device.createBindGroup({layout:depthPipeline.getBindGroupLayout(0),entries:[
        {binding:0,resource:texture.createView()},{binding:1,resource:{buffer:storage}}]}));
      compute.dispatchWorkgroups(Math.ceil(width/8),Math.ceil(height/8));compute.end();
      encoder.copyBufferToBuffer(storage,0,copy,0,size);
      return async()=>{await copy.mapAsync(GPUMapMode.READ);const a=new Uint8Array(copy.getMappedRange()).slice();
        copy.unmap();copy.destroy();storage.destroy();return a;};
    }
    window.draw = async ({offset,pose,grab=false,geometry=false,exportStart=false,faultPoints,inject})=>{
      const view=initialView("lagune");
      view.eye.addScaledVector(view.right,offset);
      collectWater=waterProbe&&grab;
      faults?.prepare(inject,faultPoints);
      const frame=renderer.render(view,{waterTime});
      const clearRead=clearProbe?.readFrame();
      if(attachments?.[0].label==="Raw surface positions" &&
        (canonicalPosition?.label!=="Resolved surface positions" || canonicalPosition===attachments[0])) {
        throw Error("Die Lichtgruppe muss die kanonische Position aus dem Resolve lesen");
      }
      if(faultPoints){
        const output=canvas.getContext("webgpu").getCurrentTexture();
        const samples=await faults.sample(faultPoints,output,frame.done);
        await frame.gpu;
        if(fatal)throw Error(fatal);
        return {...samples,step,updates,phase,history};
      }
      let photo, rawGeometry,geometryChanges;
      if(grab){
        const texture=canvas.getContext("webgpu").getCurrentTexture();
        if(texture.format!=="bgra8unorm" && texture.format!=="rgba8unorm")throw Error(texture.format);
        const encoder=device.createCommandEncoder();
        const color=readTexture(encoder,texture,0,0,1920,1080,4);
        const geometryReads=geometry ? [canonicalPosition??attachments[0],attachments[1]].map((t,i)=>{
          if(t.format!==["rgba32float","rgba16float"][i])throw Error(t.format);
          return readTexture(encoder,t,clip.x,clip.y,clip.width,clip.height,i===0?16:8);
        }):[];
        const {x,y,width,height}=waterBand,stride=renderer.lagoonStats().lightStride;
        const waterReads=collectWater?[preWaterRead,...attachments.map((t,i)=>readTexture(encoder,t,x,y,width,height,i===0?16:8)),
          ...[currentLight,previousLight].map(t=>readTexture(encoder,t,x/stride,y/stride,width/stride,height/stride,4)),
          ...(control==="mrt"?[...prePlantReads,readDepth(encoder,depthTexture),
            ...oldAttachments.map((t,i)=>readTexture(encoder,t,x,y,width,height,i===0?16:8))]:[])]:[];
        device.queue.submit([encoder.finish()]);
        geometryChanges=[];
        rawGeometry=await Promise.all(geometryReads.map(async (read,attachment)=>{
          const bytes=await read(),old=priorGeometry[attachment],bpp=attachment===0?16:8;
          if(old){
            let count=0;const examples=[];
            for(let i=0;i<bytes.length;i+=bpp) {
              let different=false;
              for(let c=0;c<bpp;c++)if(bytes[i+c]!==old[i+c]){different=true;break;}
              if(!different)continue;
              count++;
              if(examples.length<3){
                const floats=v=>attachment===0?Array.from(new Float32Array(v.buffer,i,4)):Array.from(new Uint16Array(v.buffer,i,4));
                examples.push({x:clip.x+i/bpp%clip.width,y:clip.y+Math.floor(i/bpp/clip.width),old:floats(old),now:floats(bytes)});
              }
            }
            geometryChanges[attachment]={count,examples};
          }
          priorGeometry[attachment]=bytes;
          const hash=await crypto.subtle.digest("SHA-256",bytes);
          return Array.from(new Uint8Array(hash),v=>v.toString(16).padStart(2,"0")).join("");
        }));
        const data=await color(), pixels=new Uint32Array(data.buffer),old=fullHistory.get(pose);
        let changed=0,largeRGB=0,largeLuma=0,dark=0,light=0,lastChanged=0,minLuma=255,maxLuma=0;
        const examples=[];
        const bgra=texture.format==="bgra8unorm";
        const rgba=(b,i)=>[b[i+(bgra?2:0)],b[i+1],b[i+(bgra?0:2)],b[i+3]];
        const luma=v=>(54*(bgra?(v>>>16)&255:v&255)+183*((v>>>8)&255)+19*(bgra?v&255:(v>>>16)&255))>>>8;
        for(let i=0;i<pixels.length;i++) {
          const v=pixels[i],y=luma(v);
          minLuma=Math.min(minLuma,y);maxLuma=Math.max(maxLuma,y);
          if(y<8)dark++;
          if(y>247)light++;
          if(lastImage && lastImage[i]!==v)lastChanged++;
          if(!old||old[i]===v)continue;
          changed++;const w=old[i];
          if(examples.length<5)examples.push({x:i%1920,y:Math.floor(i/1920),old:w,now:v});
          if(Math.abs(y-luma(w))>=64)largeLuma++;
          if(Math.max(Math.abs((v&255)-(w&255)),Math.abs(((v>>>8)&255)-((w>>>8)&255)),Math.abs(((v>>>16)&255)-((w>>>16)&255)))>=64)largeRGB++;
        }
        if(maxLuma-minLuma<32)throw Error("Szenenframe ohne ausreichende Helligkeitsspanne");
        fullHistory.set(pose,pixels);lastImage=pixels;
        const crop=new ImageData(clip.width,clip.height);
        for(let y=0;y<clip.height;y++)for(let x=0;x<clip.width;x++){
          const i=4*((y+clip.y)*1920+x+clip.x),o=4*(y*clip.width+x);
          crop.data[o]=data[i+(bgra?2:0)];crop.data[o+1]=data[i+1];crop.data[o+2]=data[i+(bgra?0:2)];crop.data[o+3]=data[i+3];
        }
        const target=new OffscreenCanvas(clip.width,clip.height);target.getContext("2d").putImageData(crop,0,0);
        const png=new Uint8Array(await (await target.convertToBlob({type:"image/png"})).arrayBuffer()).toBase64();
        photo={png,full:{changed:old?changed:null,largeRGB,largeLuma,dark,light,minLuma,maxLuma,lastChanged,examples}};
        const spots=(offset===.04?[[635,390],[634,391],[635,391]]:[]).concat(
          changed>0&&changed<=16?examples.map(({x,y})=>[x,y]):[]);
        if(spots.length){
          const spotEncoder=device.createCommandEncoder();
          const reads=spots.map(([xx,yy])=>[attachments[0],canonicalPosition,attachments[1]].map(
            (t,i)=>readTexture(spotEncoder,t,xx,yy,1,1,i===2?8:16)));
          device.queue.submit([spotEncoder.finish()]);
          photo.spots=await Promise.all(reads.map(async(row,i)=>{
            const [r,p,n]=await Promise.all(row.map(read=>read()));
            return {x:spots[i][0],y:spots[i][1],raw:Array.from(new Float32Array(r.buffer)),
              canonical:Array.from(new Float32Array(p.buffer)),normal:Array.from({length:4},(_,k)=>new DataView(n.buffer).getFloat16(2*k,true))};
          }));
        }
        if(collectWater){
          if(!groupMatches)throw Error("Compose liest andere Position/Normalen als der aktuelle Pflanzenpass");
          const water={bands:await Promise.all(waterReads.map(read=>read())),pixels:data,set:lastUsedSet};
          const oldWater=waterHistory.get(pose);
          function channels(w,xx,yy){
            const [preWater,p,n,lit,prior]=w.bands,local=(yy-y)*width+xx-x;
            const half=(Math.floor((yy-y)/stride)*(width/stride)+Math.floor((xx-x)/stride))*4;
            const half4=(a,i)=>faultModule.readRgba16Float(new DataView(a.buffer),i);
            const point=b=>Array.from(new Float32Array(b.buffer,local*16,4));
            const z=b=>new DataView(b.buffer).getFloat32(local*4,true);
            const mrt=w.bands.length>5?{set:w.set,prePlantPosition:point(w.bands[5]),prePlantNormal:half4(w.bands[6],local*8),
              prePlantDepth:z(w.bands[7]),postPlantDepth:z(w.bands[8]),
              priorPosition:point(w.bands[9]),priorNormal:half4(w.bands[10],local*8)}:{};
            return {final:rgba(w.pixels,4*(yy*1920+xx)),preWaterLinearRgba:half4(preWater,local*8),...mrt,
              position:Array.from(new Float32Array(p.buffer,local*16,4)),normal:half4(n,local*8),
              currentLight:new DataView(lit.buffer).getUint32(half,true),priorLight:new DataView(prior.buffer).getUint32(half,true)};
          }
          let preWaterLinearRgbChanges=null;
          if(oldWater){
            const previous=new DataView(oldWater.bands[0].buffer), current=new DataView(water.bands[0].buffer);
            let changedPixels=0, maxChannelDelta=0;
            for(let i=0;i<current.byteLength;i+=8){
              let delta=0;
              for(let c=0;c<6;c+=2)delta=Math.max(delta,Math.abs(current.getFloat16(i+c,true)-previous.getFloat16(i+c,true)));
              if(delta)changedPixels++;
              maxChannelDelta=Math.max(maxChannelDelta,delta);
            }
            preWaterLinearRgbChanges={changed:changedPixels,maxChannelDelta};
          }
          photo.water={preWaterFormat:"rgba16float",preWaterLinearRgbChanges,
            watch:watchPoints.map(([xx,yy])=>({x:xx,y:yy,...channels(water,xx,yy)})),changes:[]};
          if(oldWater&&changed>0&&changed<=100){
            for(let yy=y;yy<y+height;yy++)for(let xx=x;xx<x+width;xx++){
              const i=yy*1920+xx;if(old[i]===pixels[i])continue;
              photo.water.changes.push({x:xx,y:yy,old:channels(oldWater,xx,yy),now:channels(water,xx,yy)});
            }
          }
          waterHistory.set(pose,water);
        }
        if(exportStart){
          const full=new ImageData(1920,1080);
          full.data.set(data);
          if(bgra)for(let i=0;i<data.length;i+=4){full.data[i]=data[i+2];full.data[i+2]=data[i];}
          const image=new OffscreenCanvas(1920,1080);
          image.getContext("2d").putImageData(full,0,0);
          photo.startPng=new Uint8Array(await (await image.convertToBlob({type:"image/png"})).arrayBuffer()).toBase64();
        }
      }
      const [,gpu]=await Promise.all([frame.done,frame.gpu]);
      if(fatal) throw Error(fatal);
      if(canvas.width!==1920 || canvas.height!==1080) throw Error("Falsche Renderauflösung");
      return {step,updates,phase,history,rawGeometry,geometryChanges,gpu,clear:await clearRead,...photo};
    };
    const camera=initialView("lagune");
    return {adapter:renderer.adapterInfo,lightStride:renderer.lagoonStats().lightStride,
      camera:{eye:camera.eye.toArray(),forward:camera.forward.toArray(),up:camera.up.toArray(),right:camera.right.toArray(),tangent:camera.tangent}};
  },{seed,cell,waterTime,quality:Number(level),control,clip});
  assert.equal(log.setup.adapter.device.toLowerCase(),"0x744c");
  assert.equal(log.setup.adapter.isFallbackAdapter,false);
  assert.equal(log.setup.lightStride,[0,4,2,1][Number(level)]);
  if(control.endsWith("32")){
    log.clearFrames=[];
    for(let i=0;i<32;i++){
      const offset=i<28?0:[.02,.04,.06,.03][i-28];
      const frame=await page.evaluate(dx=>window.draw({offset:dx}),offset);
      assert.equal(frame.clear.frame,i+1);
      log.clearFrames.push({offset,...frame});
    }
    assert(log.clearFrames[0].clear.positiveControl);
  }else if(control.startsWith("spots")){
    const groups=[
      {label:"Stufe 2 · Fernterrain",offset:.04,state:"vorher",points:[[635,390],[634,391],[635,391]],rects:[[635,390,1],[634,391,2]]},
      {label:"Stufe 1 · links unten",offset:0,state:"nachher",points:[[450,979],[451,979]],rects:[[450,979,2]]},
      {label:"Stufe 1 · links",offset:.04,state:"nachher",points:[[310,786],[311,786]],rects:[[310,786,2]]},
      {label:"Stufe 3 · Pflanze",offset:.06,state:"nachher",points:[[1434,330]],rects:[[1434,330,1]]}
    ];
    log.targeted=[];
    for(const state of ["vorher","nachher"]){
      if(state==="nachher")log.simulation=await page.evaluate(()=>window.advanceBlast());
      for(const group of groups.filter(g=>g.state===state)){
        const samples=[],call=(offset,inject)=>page.evaluate(a=>window.draw(a),{offset,faultPoints:group.points,inject});
        for(let i=0;i<8;i++){
          await call(group.offset+.02);
          samples.push(await call(group.offset));
        }
        await call(group.offset+.02);
        const injected=await call(group.offset,{rects:group.rects});
        assert(injected.data.every(p=>p.raw.every(x=>x===0)),"Nullausfall fehlt");
        const colors=s=>s.data.map(p=>p.color);
        const naturalStable=samples.every(s=>JSON.stringify(colors(s))===JSON.stringify(colors(samples[0])));
        const injectionStable=JSON.stringify(colors(samples[0]))===JSON.stringify(colors(injected));
        log.targeted.push({...group,samples,injected,naturalStable,injectionStable});
      }
    }
    if(control==="spots-check")assert(log.targeted.every(g=>g.naturalStable&&g.injectionStable),"Ausgewählte Fahrtpixel wechseln ihre Farbe");
  } else if(control.startsWith("fault")) {
    const call=args=>page.evaluate(a=>window.draw(a),{offset:0,...args});
    for(let i=0;i<5;i++)await call({});
    const grid=[];
    for(let y=548;y<=612;y+=4)for(let x=911;x<=1019;x+=4)grid.push([x,y],[x+1,y]);
    const before=await call({faultPoints:grid});
    const wall=before.data.find((v,i)=>i%2===0 && v.raw[3]===1 && Math.abs(v.normal[1])<.1 &&
      before.data[i+1].raw[3]===1 && v.normal.every((c,k)=>c===before.data[i+1].normal[k]));
    assert(wall,"Kein gültiges benachbartes Wandpixelpaar in der Felsregion");
    const shoreGrid=[];
    for(let y=576;y<=808;y+=8)for(let x=612;x<=1512;x+=12)shoreGrid.push([x,y],[x+1,y]);
    const shoreSample=await call({faultPoints:shoreGrid});
    const cam=log.setup.camera;
    const depthOnlyY=p=>{
      const vertical=(1-2*(p.y+.5)/1080)*cam.tangent;
      const horizontal=(2*(p.x+.5)/1920-1)*cam.tangent*1920/1080;
      const rayY=cam.forward[1]+vertical*cam.up[1]+horizontal*cam.right[1];
      return cam.eye[1]+rayY*.08/(Math.fround(1.0000714)-p.depth);
    };
    const atSea=p=>p.raw[3]===1&&p.normal[1]===1&&Math.abs(p.raw[1]-3)<.00001;
    const shorePairs=shoreSample.data.filter((p,i)=>i%2===0&&atSea(p)&&atSea(shoreSample.data[i+1]));
    assert(shorePairs.length,"Keine koplanare Sandfläche auf Meereshöhe im echten Bodenpuffer");
    shorePairs.sort((a,b)=>depthOnlyY(a)-depthOnlyY(b));
    const shore=shorePairs[0];
    const points=[[1328,890],[1329,890],[1482,888],[1483,888],[wall.x,wall.y],[wall.x+1,wall.y],
      [shore.x,shore.y],[shore.x+1,shore.y],[10,10]];
    const clean=await call({faultPoints:points});
    assert.equal(clean.data.at(-1).raw[3],0,"Himmelskontrolle enthält Geometrie");
    assert.equal(clean.data.at(-1).depth,1);
    assert.equal(clean.repairShaders,1,"Erwartetes Resolve-Modul nicht geladen");
    log.faults={points,clean,cases:[],shore:{pairs:shorePairs.length,selected:shore,depthOnlyY:depthOnlyY(shore)}};
    for (const [label,target] of [["Wasser-Q1",0],["Wasser-Q3",2],["Felswand",4],["Sand auf Meereshöhe",6]]) {
      for (const cold of [false,true]) {
        if(cold)await call({offset:.06});
        const injected=await call({faultPoints:points,inject:points[target]});
        const check={label,cold,target,injected};
        const pair=injected.data.slice(target,target+2);
        check.colorEqual=pair.every((p,i)=>JSON.stringify(p.color)===JSON.stringify(clean.data[target+i].color));
        check.positionExact=pair.every((p,i)=>JSON.stringify(p.canonical)===JSON.stringify(clean.data[target+i].raw));
        check.inputsValid=pair.every((p,i)=>p.raw.every(v=>v===0) && clean.data[target+i].raw[3]>0 &&
          p.depth===clean.data[target+i].depth && JSON.stringify(p.normal)===JSON.stringify(clean.data[target+i].normal));
        assert(check.inputsValid,"Einspeisung änderte Tiefe/Normale oder traf leeren Raum");
        assert.deepEqual(injected.data.at(-1),clean.data.at(-1),"Himmel fälschlich gefüllt");
        const projectedDepth=point=>{
          const z=cam.forward.reduce((sum,n,i)=>sum+(point[i]-cam.eye[i])*n,0);
          return Math.fround(1.0000714)-.08/z;
        };
        check.geometry=pair.map((p,i)=>{
          const ref=clean.data[target+i],axis=ref.normal.findIndex(n=>Math.abs(n)===1);
          assert(axis>=0&&axis<3,"Empfänger ist nicht achsparallel");
          return {axis,rawPlane:ref.raw[axis],resolvedPlane:p.canonical[axis],
            layerEqual:p.canonical[3]===ref.raw[3],
            projectedDepthDifference:Math.abs(projectedDepth(ref.raw)-projectedDepth(p.canonical)),
            distanceMeters:Math.hypot(...[0,1,2].map(k=>p.canonical[k]-ref.raw[k]))};
        });
        log.faults.cases.push(check);
        await call({faultPoints:points});
      }
    }
    log.simulation=await page.evaluate(()=>window.advanceBlast());
    // At this pair the blast removes the nearer rock surface. The original
    // image still occupies history when the first post-blast frame is rendered.
    const removedPair=[[943,556],[944,556]];
    const firstPostBlast=await call({faultPoints:removedPair,inject:removedPair[0]});
    const after=await call({faultPoints:grid});
    const removed=grid.findIndex(([x,y])=>x===removedPair[0][0]&&y===removedPair[0][1]);
    assert(removed>=0 && removedPair.every((_,i)=>after.data[removed+i].depth>before.data[removed+i].depth+0.00001),"Sprengung legte keine tiefere Fläche frei");
    log.faults.removed={before:before.data.slice(removed,removed+2),after:after.data.slice(removed,removed+2),injected:firstPostBlast};
    // Recorded in fels-ebene-finale-stufe3: a plausible far rock position,
    // retained in the raw target behind the actually visible owner-31 plant.
    const behind=[-26.840656280517578,18.370492935180664,112,2];
    const plantPoints=[[1434,330],[1433,330],[1435,330],[10,10]],plantOffset=.06;
    for(let i=0;i<5;i++)await call({offset:plantOffset});
    const plantClean=await call({offset:plantOffset,faultPoints:plantPoints});
    assert.equal(plantClean.data[0].raw[3],3);
    assert.equal(plantClean.data[0].normal[3],31);
    log.faults.nonzero={source:"fels-ebene-finale-stufe3/nachher/fahrt/16",behind,clean:plantClean,cases:[]};
    for(const cold of [false,true]){
      if(cold)await call({offset:.04});
      const injected=await call({offset:plantOffset,faultPoints:plantPoints,inject:{rects:[[1434,330,1]],value:behind}});
      const seen=injected.data[0],healthy=plantClean.data[0];
      assert.deepEqual(seen.raw,behind);
      assert.equal(seen.depth,healthy.depth);assert.deepEqual(seen.normal,healthy.normal);
      assert.deepEqual(injected.data.slice(1),plantClean.data.slice(1),"Nachbar oder Himmel änderte sich");
      log.faults.nonzero.cases.push({cold,injected,colorEqual:JSON.stringify(seen.color)===JSON.stringify(healthy.color),
        positionExact:JSON.stringify(seen.canonical)===JSON.stringify(healthy.raw)});
      await call({offset:plantOffset});
    }
    // A real owner-53 plant point from the previous near-plant probe is valid
    // for the same layer, but incompatible with this receiver's measured depth.
    const wrongPlant=[14.426263809204102,6.187516689300537,11.285491943359375,3];
    log.faults.sameClass={source:"fels-fern-punktprobe-stufe1-01/(450,979)",wrongPlant,cases:[]};
    for(const cold of [false,true]){
      if(cold)await call({offset:.04});
      const injected=await call({offset:plantOffset,faultPoints:plantPoints,inject:{rects:[[1434,330,1]],value:wrongPlant}});
      const seen=injected.data[0],healthy=plantClean.data[0];
      assert.deepEqual(seen.raw,wrongPlant);assert.equal(seen.depth,healthy.depth);
      assert.deepEqual(seen.normal,healthy.normal);assert.equal(seen.plane,healthy.plane);
      assert.deepEqual(injected.data.slice(1),plantClean.data.slice(1));
      log.faults.sameClass.cases.push({cold,injected,colorEqual:JSON.stringify(seen.color)===JSON.stringify(healthy.color),
        positionExact:JSON.stringify(seen.canonical)===JSON.stringify(healthy.raw)});
      await call({offset:plantOffset});
    }
    if(control==="fault"){
      assert(firstPostBlast.data.every((v,i)=>v.raw.every(c=>c===0) && v.canonical[3]===after.data[removed+i].raw[3] &&
        JSON.stringify(v.color)===JSON.stringify(after.data[removed+i].color) &&
        JSON.stringify(v.canonical)!==JSON.stringify(before.data[removed+i].raw)),"Sprengloch erhält falsche Fläche/Farbe");
      assert(log.faults.cases.every(c=>c.colorEqual),"Farbe springt bei gezielt verlorener Position");
      for(const check of log.faults.cases){
        if(!check.cold)assert(check.positionExact,"Warme Rekonstruktion weicht bitweise ab");
        for(const g of check.geometry){
          assert(g.layerEqual && g.rawPlane===g.resolvedPlane,"Flächenklasse oder tatsächliche Voxelebene falsch");
          assert(g.projectedDepthDifference<=1/0xffffff,"Projizierter Tiefenfehler größer als ein D24-Schritt");
        }
      }
      assert(log.faults.nonzero.cases.every(c=>c.colorEqual&&c.injected.data[0].canonical[3]===3),
        "Gültige aber verdeckte Fernterrainposition verändert die sichtbare Pflanze");
      assert(log.faults.nonzero.cases[0].positionExact,"Bei ruhender Szene muss die Pflanzenposition bitgleich sein");
      assert(log.faults.sameClass.cases.every(c=>c.colorEqual)&&log.faults.sameClass.cases[0].positionExact,
        "Pflanzenposition gleicher Klasse mit falscher Tiefe verändert die sichtbare Farbe");
    }else{
      assert(log.faults.cases.every(c=>!c.colorEqual),"Fehlerinjektion ohne Resolve muss Sichtfehler erzeugen");
      assert(log.faults.nonzero.cases.every(c=>!c.colorEqual),"Verdeckte Fernterrainposition muss ohne Reparatur einen sichtbaren Farbfehler erzeugen");
      assert(log.faults.sameClass.cases.every(c=>!c.colorEqual),"Ohne Reparatur muss der Punkt falscher Tiefe die Farbe verändern");
    }
  } else {
  for(const state of ["vorher","nachher"]) {
    if(state==="nachher") {
      log.simulation = await page.evaluate(()=>window.advanceBlast());
      assert(log.simulation.blast.removedCells>0);
    }
    const modes=state==="vorher"?["fest","fahrt","stopp-sofort","stopp"]:["sprengung-sofort","fest","fahrt","stopp-sofort","stopp"];
    for(const mode of modes) {
      const fixed=mode!=="fahrt";
      const transition=mode.endsWith("-sofort");
      if(fixed && !transition) for(let i=0;i<16;i++) {
        const {clear}=await page.evaluate(()=>window.draw({offset:0}));
        if(clear)log.clearWarmups.push({state,mode,index:i,clear});
      }
      await page.evaluate(()=>window.resetCapture());
      const previous=new Map();
      const phases=new Map();
      const series={state,mode,frames:[]};
      log.series.push(series);
      for(let index=0;index<(transition?8:fixed?12:28);index++) {
        // Seven poses advance against the four frame phases. Each pose is revisited four times.
        const offsets=[.02,.04,.06,.03,0,-.03,-.01];
        const pose=fixed?0:index%7, offset=fixed?0:offsets[pose];
        const exportStart=state==="vorher" && mode==="fest" && index===2 && Number(level)===2;
        const {png:base64,startPng,...snapshot}=await page.evaluate(args=>window.draw(args),{offset,pose,grab:true,geometry:fixed && index<8,exportStart});
        if(exportStart) {
          const png=Buffer.from(startPng,"base64"),rgba=PNG.sync.read(png).data;
          await writeFile(path.join(out,"start-frame-19.png"),png);
          const original=PNG.sync.read(await readFile(path.resolve(out,"../../vergleich/vorher/start-stufe-2.png")));
          assert.equal(original.width,1920);assert.equal(original.height,1080);
          let changed=0,maxChannel=0;
          for(let i=0;i<rgba.length;i+=4) if(rgba.readUInt32LE(i)!==original.data.readUInt32LE(i)) {
            changed++;
            for(let c=0;c<4;c++)maxChannel=Math.max(maxChannel,Math.abs(rgba[i+c]-original.data[i+c]));
          }
          log.startImage={frame:19,changed,maxChannel,rgbaSha256:sha(rgba),originalRgbaSha256:sha(original.data)};
        }
        assert.equal(snapshot.step,state==="vorher"?0:180);
        assert.equal(snapshot.updates,state==="vorher"?1:181);
        const png=Buffer.from(base64,"base64");
        const image=PNG.sync.read(png);
        assert.equal(image.width,clip.width); assert.equal(image.height,clip.height);
        const prior=previous.get(pose);
        const stats=prior && compare(prior.data,image.data);
        const phaseKey=pose+"/"+snapshot.phase, priorPhase=phases.get(phaseKey);
        const samePhase=priorPhase&&compare(priorPhase.data,image.data).crop;
        phases.set(phaseKey,{data:image.data,index});
        series.frames.push({index,pose,offset,...snapshot,comparison:prior?.index,stats,priorPhase:priorPhase?.index,samePhase});
        if(index<4 && fixed || pose===0 && !fixed) await writeFile(path.join(out,`${state}-${mode}-${index}.png`),png);
        previous.set(pose,{index,data:image.data});
      }
      const maxRock=Math.max(...series.frames.map(f=>f.stats?.rock.max??0));
      console.log(state,mode,"max. Fels-Kanaldifferenz",maxRock);
    }
  }
  for(const s of log.series) {
    if(s.mode==="fahrt") {
      assert(s.frames.slice(1).every(f=>f.full.lastChanged>0),"Kamerabewegung ohne Bildwirkung");
    } else {
      const geometry=s.frames.filter(f=>f.rawGeometry?.length);
      assert.equal(geometry.length,8);
      assert.equal(new Set(geometry.map(f=>f.rawGeometry.join("/"))).size,1,"Bewegter G-Puffer bei fester Pose");
    }
  }
  const [before,after]=await Promise.all(["vorher","nachher"].map(async state=>
    PNG.sync.read(await readFile(path.join(out,state+"-fest-0.png"))).data));
  log.blastPixelChange=compare(before,after);
  assert(log.blastPixelChange.hole.changed>100,"Sprengloch ohne Bildwirkung");
  assert.notDeepEqual(log.series[0].frames[0].rawGeometry,log.series.find(s=>s.state==="nachher" && s.mode==="fest").frames[0].rawGeometry,"G-Puffer nach Sprengung identisch");
  const unstable=log.series.filter(s=>s.frames.some(f=>(f.full.changed??0)>0));
  assert.equal(unstable.length,0,`Identische Pose liefert andere Pixel: ${unstable.map(s=>s.state+"/"+s.mode).join(", ")}`);
  }
  log.status="PASS";
} catch(e) {
  log.status="FAIL";
  log.error=String(e);
  console.error(log.error);
  process.exitCode=1;
} finally {
  if(coverBefore && page && !page.isClosed()){
    try {
      log.coverAfter=sha(PNG.sync.read(await page.screenshot()).data);
      assert.equal(log.coverBefore,log.coverAfter,"Statische Abdeckung änderte sich");
    } catch(e) {log.coverError=String(e);log.status="FAIL";process.exitCode=1;}
  }
  await browser?.close();
  await server?.close();
  await writeFile(path.join(out,"messung.json"),JSON.stringify(log,null,2));
}
