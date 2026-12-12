import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { createServer } from "vite";
import { chromium } from "@playwright/test";

const out = path.resolve(process.argv[2]);
const host = JSON.parse(process.env.HESTIA_WELT_HOST);
const scale = Number(process.argv[3] ?? 2);
const control = process.argv[4] === "kontrolle";
const fog=process.argv[4]==="nebel";
const rain=process.argv[4]==="regen";
const query = "engineV2=lagune&measure=1&simd=1&kernThreads=6&qualitaet=3" +
  (fog?"&luftprobe=1&wetter=nebel&uhr=7.15":"&kamera=ufer"+(rain?"&wetter=regen":"&wetter=klar&zeitraffer=0")) +
  (control ? "&umwelt=0" : "");
await mkdir(out,{recursive:true});
const server = await createServer({ server: { host:"127.0.0.1", port:0, watch:null, hmr:false },
  cacheDir: "node_modules/.vite-welt-test", optimizeDeps: { noDiscovery:true, include:["three"] } });
let browser;
try {
  await server.listen();
  browser = await chromium.launch({ channel:"chrome", headless:false,
    args:["--enable-webgpu-developer-features","--force-high-performance-gpu","--start-maximized"] });
  const page = await browser.newPage({ viewport:{width:1280,height:720}, deviceScaleFactor:scale });
  page.on("pageerror", e => console.error(e.message));
  // As in scene-frames.ts, read rendered frames inside RAF. Retain one reference, not 60 RGBA copies.
  await page.addInitScript(()=>{
    const request = window.requestAnimationFrame.bind(window);
    let ref,context;
    window.requestAnimationFrame = cb=>request(t=>{
      const old = window.__engineV2?.frames.at(-1)?.frame;
      cb(t);
      const current = window.__engineV2?.frames.at(-1)?.frame;
      if (!current || old===current || current<50 || window.quiet?.samples.length>=60) return;
      const source=document.querySelector(".sprengplatz canvas");
      const {width,height}=source;
      context ??= new OffscreenCanvas(width,height).getContext("2d",{willReadFrequently:true});
      context.drawImage(source,0,0);
      const pixels=new Uint32Array(context.getImageData(0,0,width,height).data.buffer);
      if (!ref) {
        ref=pixels;
        window.quiet={width,height,colors:new Set(ref).size,samples:[]};
      }
      let changed=0;
      for (let i=0;i<ref.length;i++) if (ref[i]!==pixels[i]) changed++;
      window.quiet.samples.push({frame:current,changed});
    });
  });
  await page.goto("http://127.0.0.1:"+server.httpServer.address().port+"/?"+query);
  await page.bringToFront();
  const wait = async tick => {
    await page.waitForFunction(([t,c])=>window.__engineV2?.fatal ||
      (c ? window.__engineV2?.steps.at(-1)?.report.step : window.__engineV2?.umwelt?.at(-1)?.tick)>=t,[tick,control],{timeout:120000});
    const error = await page.evaluate(()=>window.__engineV2.fatal);
    assert(!error,error);
  };
  await wait(90);
  if(!fog)await page.waitForFunction(()=>window.quiet?.samples.length===60);
  const quiet=await page.evaluate(()=>window.quiet);
  if(!fog){
    assert(quiet.colors>100);
    assert(quiet.samples.every((s,i)=>s.frame===quiet.samples[0].frame+i));
    console.log("Max. geänderte Pixel",Math.max(...quiet.samples.map(s=>s.changed)));
  }
  await page.addStyleTag({content:".sprengplatz-controls {visibility:hidden}"});
  const now=()=>page.evaluate(()=>window.__engineV2.umwelt?.at(-1)?.tick ?? window.__engineV2.steps.at(-1).report.step);
  const shots=[];
  async function shot(file) {
    const before = await now();
    await page.screenshot({path:path.join(out,file+".jpg"),quality:96});
    shots.push({file,before,after:await now()});
  }
  await shot("ufer");
  await page.evaluate(()=>{
    const stream=document.querySelector("canvas").captureStream(30);
    const rec = new MediaRecorder(stream,{mimeType:"video/webm;codecs=vp9",videoBitsPerSecond:5600000});
    const parts=[];
    rec.ondataavailable=event=>parts.push(event.data);
    window.stopClip=()=>new Promise(resolve=>{
      rec.onstop=async()=>{
        for (const track of stream.getTracks()) track.stop();
        resolve(new Uint8Array(await new Blob(parts).arrayBuffer()).toBase64());
      };
      rec.stop();
    });
    rec.start();
  });
  const begin=await now();
  let tick=420;
  if(fog){
    assert(begin<240,"Rauchbeginn verpasst");
    await wait(370);await shot("rauch");
    await wait(435);await shot("gas");
    await wait(900);await shot("rueckkehr");
  }else{
  await wait(begin+30);
  await page.mouse.click(640,360);
  await page.waitForFunction(()=>window.__engineV2.steps.some(s=>s.edits.length));
  tick=await page.evaluate(()=>window.__engineV2.steps.find(s=>s.edits.length).report.step);
  await shot("anschnitt");
  await wait(tick+30);
  await shot("zulauf");
  await wait(tick+330);
  await shot("stand");
  }
  const clip=await page.evaluate(()=>window.stopClip());
  await writeFile(path.join(out,fog?"luft.webm":rain?"regen.webm":"ufer.webm"),Buffer.from(clip,"base64"));
  const clipColors = await page.evaluate(async data=>{
    const video=document.createElement("video");
    video.muted=true;
    video.src="data:video/webm;base64,"+data;
    await video.play();
    await new Promise(resolve=>video.requestVideoFrameCallback(resolve));
    const ctx=new OffscreenCanvas(320,180).getContext("2d");
    ctx.drawImage(video,0,0,320,180);
    video.pause();
    return new Set(new Uint32Array(ctx.getImageData(0,0,320,180).data.buffer)).size;
  },clip);
  assert(clipColors>100,"Leeres Video");
  if (process.argv[5]) {
    const board=await page.evaluate(async images=>{
      const canvas=document.createElement("canvas");
      canvas.width=2400;canvas.height=732;
      const c=canvas.getContext("2d");
      c.fillStyle="#101c27";c.fillRect(0,0,2400,732);
      c.fillStyle="white";c.font="24px system-ui";
      for (const [i,data] of images.entries()) {
        const image=new Image();
        image.src="data:image/"+(i?"png":"jpeg")+";base64,"+data;
        await image.decode();
        c.fillText(i?"Gestaltungsziel 8":"Hestia · Ufer nach dem Eingriff",i*1200+20,37);
        c.drawImage(image,1200*i,57,1200,675);
      }
      return canvas.toDataURL("image/jpeg",.94).split(",")[1];
    }, [(await readFile(path.join(out,"stand.jpg"))).toString("base64"),(await readFile(process.argv[5])).toString("base64")]);
    await writeFile(path.join(out,"tafel.jpg"),Buffer.from(board,"base64"));
  }
  const data=await page.evaluate(()=>{
    const {core,adapter,steps,umwelt,frames,inputs,fatal,cameraPosition}=window.__engineV2;
    return {core,adapter,umwelt,inputs,fatal,cameraPosition,visible:document.visibilityState,
      edits:steps.flatMap(s=>s.edits),gpu:frames.map(f=>f.gpu)};
  });
  await writeFile(path.join(out,"lauf.json"),JSON.stringify({host,query,scale,shots,tick,quiet,clipColors,...data},null,2));
  assert.equal(data.visible,"visible");
  assert.match(data.adapter.description,/RX 7900 XTX/i);
  assert(!data.fatal,data.fatal);
  const a=data.umwelt?.[0].water;
  for (const [i,r] of (data.umwelt??[]).entries()) {
    assert.equal(r.tick,i);
    assert.equal(r.water.volume-a.volume,r.water.boundary-a.boundary+r.runoff);
    if(i) assert(r.work<=65536);
  }
  const moving=data.umwelt?.filter(r=>r.tick>=tick && r.water.work)??[];
  console.log({shots,edit:data.edits,initial:a,flow:moving.length,first:moving[0],last:data.umwelt?.at(-1)});
  if(fog){
    assert(data.umwelt[370].air.balance[0]>0 && data.umwelt[435].air.balance[2]>0);
    assert(data.umwelt[900].air.balance[2]<data.umwelt[435].air.balance[2]);
  }else if (!control) assert(moving.length>0,"Kein Zufluss im Versuch");
} finally {
  await browser?.close();
  await server.close();
}
