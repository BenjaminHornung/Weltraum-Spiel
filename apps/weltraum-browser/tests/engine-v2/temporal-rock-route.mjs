import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "@playwright/test";
import { createServer } from "vite";

const tag=process.argv[2];
assert(/^[a-z0-9][a-z0-9-]{2,50}$/.test(tag??""),"Neuen Laufnamen angeben");
const app=fileURLToPath(new URL("../../",import.meta.url));
const out=path.resolve(app,process.argv[3]??"../../docs/hestia/engine-v2/integration-1/flimmern",tag);
await mkdir(path.dirname(out),{recursive:true});await mkdir(out);
const route="/?engineV2=lagune&measure=1&simd=1&qualitaet=2&gpu=rx&seed=17845293";
const log={route,click:[969,584],series:{},status:"RUNNING"};
const hash=b=>createHash("sha256").update(b).digest("hex");
let server,browser;
try {
  log.rendererSha256=hash(await readFile(path.join(app,"src/engine-v2/renderer.ts")));
  log.shadersSha256=hash(await readFile(path.join(app,"src/engine-v2/shaders.ts")));
  server=await createServer({root:app,configFile:false,cacheDir:"node_modules/.vite-temporal-route",
    optimizeDeps:{noDiscovery:true,include:["three"]},server:{host:"127.0.0.1",port:0,hmr:false,watch:null},
    plugins:[{name:"covered-product",configureServer(vite){
      vite.middlewares.use("/covered-product",(_req,res)=>{
        res.setHeader("Content-Type","text/html");
        res.end('<!doctype html><meta charset="utf-8"><meta name="color-scheme" content="dark"><style>html,body{background:#17191b;margin:0}iframe,aside{position:fixed;inset:0;width:100%;height:100%;border:0}aside{background:#17191b;pointer-events:none}</style><iframe></iframe><aside></aside>');
      });
    }}]});
  await server.listen();
  browser=await chromium.launch({channel:"chrome",headless:false,args:["--enable-webgpu-developer-features",
    "--force-high-performance-gpu","--force-dark-mode","--force-device-scale-factor=1","--start-maximized"]});
  log.browser=browser.version();
  const page=await browser.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1});
  await page.addInitScript(()=>{
    if(!location.search.includes("engineV2=lagune"))return;
    let device,context,remaining=0,frames=[],resolveBatch,rejectBatch;
    const marked=new WeakSet(),commands=new WeakSet();
    const configure=GPUCanvasContext.prototype.configure;
    GPUCanvasContext.prototype.configure=function(desc){
      device=desc.device;context=this;
      return configure.call(this,{...desc,usage:(desc.usage??GPUTextureUsage.RENDER_ATTACHMENT)|GPUTextureUsage.COPY_SRC});
    };
    const pass=GPUCommandEncoder.prototype.beginRenderPass;
    GPUCommandEncoder.prototype.beginRenderPass=function(desc){
      if(desc.label==="Lagoon water")marked.add(this);
      return pass.call(this,desc);
    };
    const finish=GPUCommandEncoder.prototype.finish;
    GPUCommandEncoder.prototype.finish=function(...args){
      const cmd=finish.apply(this,args);if(marked.has(this))commands.add(cmd);return cmd;
    };
    const submit=GPUQueue.prototype.submit;
    GPUQueue.prototype.submit=function(commandList){
      const list=Array.from(commandList);
      if(!remaining||!list.some(cmd=>commands.has(cmd)))return submit.call(this,list);
      const texture=context.getCurrentTexture(),{width,height}=texture;
      if(width!==1920||height!==1080||!["rgba8unorm","bgra8unorm"].includes(texture.format))throw Error("Falsches Ausgabeformat");
      const buffer=device.createBuffer({size:width*height*4,usage:GPUBufferUsage.MAP_READ|GPUBufferUsage.COPY_DST});
      const encoder=device.createCommandEncoder();
      encoder.copyTextureToBuffer({texture},{buffer,bytesPerRow:width*4},[width,height]);
      submit.call(this,[...list,encoder.finish()]);
      const info={at:performance.now(),step:window.__engineV2?.steps.at(-1)?.report.step};
      const job=buffer.mapAsync(GPUMapMode.READ).then(()=>{
        const words=new Uint32Array(buffer.getMappedRange()).slice();
        buffer.unmap();buffer.destroy();return {words,info};
      });
      frames.push(job);
      if(--remaining===0) {
        Promise.all(frames).then(batch=>{
          let previous;
          const stats=batch.map(({words,info})=>{
            let dark=0,bright=0,min=255,max=0,changed=0,largeLuma=0,total=0;
            const bgra=texture.format==="bgra8unorm";
            const luma=v=>(54*(bgra?(v>>>16)&255:v&255)+183*((v>>>8)&255)+19*(bgra?v&255:(v>>>16)&255))>>>8;
            for(let i=0;i<words.length;i++){
              const v=words[i],y=luma(v);min=Math.min(min,y);max=Math.max(max,y);total+=y;
              if(y<8)dark++;if(y>247)bright++;
              if(previous&&v!==previous[i]){changed++;if(Math.abs(y-luma(previous[i]))>=64)largeLuma++;}
            }
            const result={...info,min,max,mean:total/words.length,dark,bright,changed:previous?changed:null,largeLuma};
            previous=words;return result;
          });
          frames=[];resolveBatch(stats);
        }).catch(rejectBatch);
      }
    };
    window.captureRafFrames=n=>new Promise((resolve,reject)=>{
      if(remaining||frames.length)throw Error("Batch bereits aktiv");
      remaining=n;resolveBatch=resolve;rejectBatch=reject;
    });
  });
  await page.bringToFront();
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/covered-product`);
  const cover=await page.screenshot();
  await writeFile(path.join(out,"deckbild.png"),cover);
  await page.evaluate(url=>{document.querySelector("iframe").src=url;},route);
  const element=await page.locator("iframe").elementHandle(),frame=await element.contentFrame();
  await frame.waitForFunction(()=>document.querySelector(".sprengplatz")?.dataset.state==="ready",null,{timeout:90000});
  log.coverBefore=hash(cover);
  log.adapter=await frame.evaluate(()=>window.__engineV2.adapter);
  assert.equal(log.adapter.device.toLowerCase(),"0x744c");assert.equal(log.adapter.isFallbackAdapter,false);
  const capture=async()=>frame.evaluate(()=>Promise.race([window.captureRafFrames(16),
    new Promise((_,reject)=>setTimeout(()=>reject(Error("16 fertige Produktbilder fehlen")),30000))]));
  log.series.before=await capture();
  await page.mouse.click(...log.click);
  await frame.waitForFunction(()=>window.__engineV2.steps.some(s=>s.edits.includes("sphere")));
  log.series.after=await capture();
  await frame.waitForFunction(()=>{
    const p=window.__engineV2,e=p.steps.find(s=>s.edits.includes("sphere"));
    return e && p.frames.at(-1)?.step >= e.report.step+180;
  },null,{timeout:45000});
  log.series.late=await capture();
  const eye=await frame.evaluate(()=>window.__engineV2.cameraPosition);
  await page.keyboard.down("KeyD");
  try {
    await frame.waitForFunction(start=>Math.hypot(...window.__engineV2.cameraPosition.map((n,i)=>n-start[i]))>.1,
      eye,{timeout:10000});
  } finally {await page.keyboard.up("KeyD");}
  const moved=await frame.evaluate(()=>window.__engineV2.cameraPosition);
  log.camera={before:eye,after:moved,distanceMeters:Math.hypot(...moved.map((n,i)=>n-eye[i]))};
  assert(log.camera.distanceMeters>.1,"Normale Kamerabewegung blieb ohne Wirkung");
  log.series.afterCameraStop=await capture();
  log.product=await frame.evaluate(()=>{
    const p=window.__engineV2,e=p.steps.find(s=>s.edits.includes("sphere"));
    return {fatal:p.fatal,visibility:document.visibilityState,inputs:p.inputs,blast:e.report.step,removed:e.report.removedCells,
      quality:p.quality,frames:p.frames.length,lastStep:p.steps.at(-1)?.report.step};
  });
  log.coverAfter=hash(await page.screenshot());
  assert.equal(log.coverBefore,log.coverAfter);assert.equal(log.product.visibility,"visible");
  assert(!log.product.fatal && log.product.removed>0 && log.product.inputs.length===1);
  for(const series of Object.values(log.series)){
    assert.equal(series.length,16);
    assert(series.every(f=>f.max-f.min>32),"Leeres Produktbild");
    assert(series.every(f=>f.largeLuma<1920*1080/2),"Mehrheit des Bildes springt um mindestens 64 Helligkeitsstufen");
  }
  log.status="PASS";
} catch(e) {log.status="FAIL";log.error=String(e);process.exitCode=1;console.error(log.error);}
finally {await browser?.close();await server?.close();await writeFile(path.join(out,"messung.json"),JSON.stringify(log,null,2));}
