import { expect } from "@playwright/test";
import { writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import type { CityIdleStep } from "../../../src/engine-v2/stadtblock/cityView.worker";
import { summarizeCityRun, type GpuFrame } from "./cityRunMetrics";
import { test, assertDarkCover } from "../covered-page";
import { expectRx7900Xtx } from "../rx-adapter";

type Capture = "uebersicht" | "vorher" | "gedreht" | "bewegung" | "ruhe";
interface CitySnapshot {
  state:string; frames:number; renderedStep:number; renderedCamera:string; eye:number[];
  projection:{forward:number[];right:number[];up:number[];tangent:number;aspect:number};
  variant:string; adapter:Parameters<typeof expectRx7900Xtx>[0];
  city?:{occupiedCells:number;step:number};
  idleSamples:CityIdleStep[];
  gpuFrames:GpuFrame[]; pendingGpuFrames:number;
  stepSamples:{step:number;coreMs:number;callMs:number}[];
  toy?:{ action?:"push"|"rotateAndRelease"; moving:boolean; released:boolean; settled:boolean; step:number; instances:number;
    cells:number; particleCells:number; poses:number[][] };
}
declare global {
  interface Window {
    __stadtblock?:CitySnapshot;
    __cityPictures?:Partial<Record<Capture,{png:string;step:number;poses:number[][]}>>;
  }
}

test("Stadtblock: Kern-Snapshot und freie Kamera im normalen Einstieg",async({page},testInfo)=>{
  const worker = page.waitForEvent("worker", worker=>worker.url().includes("cityView.worker"));
  const simd = process.env.HESTIA_CITY_WASM === "scalar" ? 0 : 1;
  await page.goto(`/?engineV2=stadtblock&measure=1&simd=${simd}`);
  await worker;
  await expect(page.getByText("Stadtansicht bereit.",{exact:true})).toBeVisible();
  await page.waitForFunction(()=>window.__stadtblock?.renderedCamera==="overview");
  const initial = await page.evaluate(()=>window.__stadtblock!);
  expect(initial.city?.occupiedCells).toBe(2946022);
  expect(initial.variant).toBe(simd ? "simd" : "scalar");
  if (process.env.HESTIA_V2_GPU === "rx") expectRx7900Xtx(initial.adapter);

  expect(initial.toy).toBeUndefined();
  const cameras = page.getByRole("group",{name:"Kamera"});
  await expect(page.getByRole("button")).toHaveCount(2);
  await expect(cameras.getByRole("button",{name:"Übersicht"})).toHaveAttribute("aria-pressed","true");
  await page.waitForFunction(()=>window.__stadtblock!.renderedStep > 120 && !window.__stadtblock!.pendingGpuFrames);
  const end = await page.evaluate(()=>window.__stadtblock!);
  const summary = summarizeCityRun(end.idleSamples,end.gpuFrames,120,2946022);
  expect(summary.stateHash).toBe("6f76970cfcf45fd7");
  if (process.env.HESTIA_V2_GPU === "rx") expect(summary.gpuMs?.max).toBeGreaterThan(0);
  await writeFile(testInfo.outputPath("stadtansicht.json"),JSON.stringify({
    variant:end.variant,adapter:end.adapter,city:end.city,renderedStep:end.renderedStep,
    idleSamples:end.idleSamples,gpuFrames:end.gpuFrames,summary,
  },null,2));
  await page.screenshot({path:testInfo.outputPath("stadtansicht.png")});
  await cameras.getByRole("button",{name:"Freie Kamera"}).click();
  await page.waitForFunction(()=>window.__stadtblock?.renderedCamera==="free");
  const eye = await page.evaluate(()=>window.__stadtblock!.eye);
  await page.keyboard.down("w");
  try {
    await page.waitForFunction(start=>window.__stadtblock!.eye.some((value,axis)=>value!==start[axis]),eye);
  } finally {
    await page.keyboard.up("w");
  }
  await cameras.getByRole("button",{name:"Übersicht"}).click();
  await page.waitForFunction(()=>window.__stadtblock?.renderedCamera==="overview");
  expect(await page.evaluate(()=>window.__stadtblock!.eye)).toEqual(initial.eye);

});

test("Stadtblock: Containerexponat, Kistenbewegung, Ruhe und freie Kamera",async({page,browser},testInfo)=>{
  const errors:string[]=[];
  page.on("pageerror",error=>errors.push(String(error)));
  page.on("response",response=>{if(response.status()>=400) errors.push(`${response.status()} ${response.url()}`);});
  await page.addInitScript(()=>{
    if(location.search.includes("engineV2=stadtblock")){
      for(const event of ["pageshow","pagehide"] as const) {
        window.addEventListener(event,e=>{
          const events=JSON.parse(sessionStorage.getItem("stadt-history")??"[]");
          events.push({event,persisted:e.persisted,at:performance.timeOrigin+performance.now()});
          sessionStorage.setItem("stadt-history",JSON.stringify(events));
        });
      }
    }
    const pictures:NonNullable<Window["__cityPictures"]>={};
    window.__cityPictures=pictures;
    const raf=window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame=draw=>raf(time=>{
      draw(time);
      if (pictures.ruhe) return;
      const state=window.__stadtblock;
      if (!state?.toy || !state.frames || state.state!=="ready") return;
      let tag:Capture;
      if (state.renderedCamera==="overview") tag="uebersicht";
      else if (state.renderedCamera!=="container") return;
      else if (!state.toy.released && state.renderedStep===0) tag="vorher";
      else if (state.toy.action==="rotateAndRelease" && state.toy.step===0 && state.renderedStep===0) tag="gedreht";
      else if (state.toy.settled && state.renderedStep===state.toy.step) tag="ruhe";
      else if (state.toy.moving && state.renderedStep===state.toy.step && state.renderedStep>=4) tag="bewegung";
      else return;
      if (pictures[tag]) return;
      const canvas=document.querySelector<HTMLCanvasElement>('canvas[aria-label="Stadtblock"]');
      if (!canvas || !canvas.width || !canvas.height) return;
      const sample=new OffscreenCanvas(48,48).getContext("2d")!;
      sample.drawImage(canvas,0,0,48,48);
      const colors=new Set(new Uint32Array(sample.getImageData(0,0,48,48).data.buffer));
      if(colors.size<32) return;
      pictures[tag]={png:canvas.toDataURL("image/png").split(",")[1],step:state.renderedStep,poses:state.toy.poses};
    });
  });
  const variant=process.env.HESTIA_CITY_WASM==="scalar"?"scalar":"simd";
  await page.goto(`/?engineV2=stadtblock&greifer=1&measure=1&simd=${variant==="simd"?1:0}`);
  await page.waitForFunction(()=>window.__cityPictures?.uebersicht);
  const original=await page.evaluate(()=>({...window.__stadtblock!,toy:window.__stadtblock!.toy!}));
  for(const x of [0,64]) for(const y of [0,16]) for(const z of [0,64]) {
    const relative=[x,y,z].map((n,i)=>n-original.eye[i]);
    const dot=(v:number[])=>relative.reduce((sum,n,i)=>sum+n*v[i],0);
    const {forward,right,up,tangent,aspect}=original.projection;
    const depth=dot(forward);
    expect(depth).toBeGreaterThan(.08);
    expect(depth).toBeLessThan(160);
    expect(Math.abs(dot(right)/(depth*tangent*aspect))).toBeLessThan(1);
    expect(Math.abs(dot(up)/(depth*tangent))).toBeLessThan(1);
  }
  expect(original.city).toBeUndefined();
  const standing=page.getByText("Containerexponat · Stadtgeometrie als Kulisse",{exact:true});
  await expect(standing).toBeVisible();
  expect(original.variant).toBe(variant);
  expect(original.toy.instances).toBe(5);
  expect(original.toy.poses).toHaveLength(original.toy.instances);
  expect(original.toy.cells).toBe(74240);
  if(process.env.HESTIA_V2_GPU==="rx") expectRx7900Xtx(original.adapter);
  const covered=process.env.HESTIA_V2_DARK_COVER==="1";
  if(covered) await assertDarkCover(page);
  await page.screenshot({path:testInfo.outputPath(covered?"deckbild.png":"stadtfenster.png")});
  await page.getByRole("button",{name:"Container ansehen"}).click();
  await page.waitForFunction(()=>window.__cityPictures?.vorher);
  await page.getByRole("button",{name:"Stapel anstoßen"}).click();
  await expect(page.getByRole("button",{name:"Stapel anstoßen"})).toBeDisabled();
  await page.waitForFunction(()=>window.__cityPictures?.ruhe,null,{timeout:45000});
  const settled=await page.evaluate(()=>({...window.__stadtblock!,toy:window.__stadtblock!.toy!}));
  await expect(standing).toBeVisible();
  const images=await page.evaluate(()=>window.__cityPictures!);
  const frames:Record<string,{sha256:string;step:number;poses:number[][]}>={};
  for(const name of ["uebersicht","vorher","bewegung","ruhe"] as const) {
    const shot=images[name];
    expect(shot,`Reales Bild: ${name}`).toBeDefined();
    const png=Buffer.from(shot!.png,"base64");
    await writeFile(testInfo.outputPath(name+".png"),png);
    frames[name]={sha256:createHash("sha256").update(png).digest("hex"),step:shot!.step,poses:shot!.poses};
  }
  expect(new Set(Object.values(frames).map(f=>f.sha256)).size).toBe(4);
  expect(frames.bewegung.step).toBeLessThan(frames.ruhe.step);
  expect(frames.bewegung.poses).not.toEqual(frames.vorher.poses);
  expect(settled.toy.settled).toBe(true);
  expect(settled.toy.action).toBe("push");
  expect(settled.toy.particleCells).toBe(0);
  expect(settled.toy.cells).toBe(original.toy.cells);
  const samples=settled.stepSamples;
  const displacement=settled.toy.poses.map((p,i)=>Math.hypot(...p.slice(0,3).map((v,a)=>v-original.toy.poses[i][a])));
  const restTiltDegrees=settled.toy.poses.map(p=>Math.acos(Math.max(-1,Math.min(1,1-2*(p[3]**2+p[5]**2))))*180/Math.PI);
  expect(samples.length).toBe(settled.toy.step);
  expect(samples.every((s,i)=>s.step===i+1 && [s.callMs,s.coreMs].every(ms=>Number.isFinite(ms)&&ms>=0))).toBe(true);
  await page.getByRole("button",{name:"Freie Kamera"}).click();
  await page.waitForFunction(()=>window.__stadtblock?.renderedCamera==="free");
  const eye=await page.evaluate(()=>window.__stadtblock!.eye);
  await page.keyboard.down("KeyD");
  try { await page.waitForFunction(a=>window.__stadtblock!.eye.some((v,i)=>Math.abs(a[i]-v)>.1),eye); }
  finally {await page.keyboard.up("KeyD");}
  await page.getByRole("button",{name:"Übersicht"}).click();
  await page.waitForFunction(()=>window.__stadtblock?.renderedCamera==="overview");
  expect(await page.evaluate(()=>window.__stadtblock!.eye)).toEqual(original.eye);
  expect(errors).toEqual([]);
  function summary(values:number[]) {
    const sorted=values.slice().sort((a,b)=>a-b);
    return {p95:sorted[Math.ceil(sorted.length*.95)-1],max:sorted.at(-1)};
  }
  await writeFile(testInfo.outputPath("stadtblock.json"),JSON.stringify({
    browser:browser.version(),covered,variant,adapter:original.adapter,original,settled,frames,
    displacementMeters:displacement,restTiltDegrees,
    coreMs:summary(samples.map(s=>s.coreMs)),wasmCallMs:summary(samples.map(s=>s.callMs)),errors,
  },null,2));
  // Playwright normally disables BFCache. The city config permits Chromium's real cache decision.
  await page.goto("about:blank");
  await page.goBack({waitUntil:"commit"});
  await page.waitForFunction(()=>window.__stadtblock?.state==="ready" &&
    window.__stadtblock.renderedCamera==="overview" && window.__stadtblock.toy?.released===false);
  const restored=await page.evaluate(()=>{
    const nav=performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming & {notRestoredReasons?:unknown};
    return {events:JSON.parse(sessionStorage.getItem("stadt-history")??"[]") as {event:string;persisted:boolean}[],
      navigation:nav.type,notRestoredReasons:nav.notRestoredReasons??null,
      current:{...window.__stadtblock!,toy:window.__stadtblock!.toy!}};
  });
  await writeFile(testInfo.outputPath("zurueck.json"),JSON.stringify(restored,null,2));
  expect(restored.events).toContainEqual(expect.objectContaining({event:"pagehide",persisted:true}));
  expect(restored.events).toContainEqual(expect.objectContaining({event:"pageshow",persisted:true}));
  expect(restored.current.toy.step).toBe(0);
  await page.getByRole("button",{name:"Container ansehen"}).click();
  await page.waitForFunction(()=>window.__cityPictures?.vorher);
  await page.getByRole("button",{name:"Stapel drehen und loslassen"}).click();
  await expect(page.getByRole("button",{name:"Stapel anstoßen"})).toBeDisabled();
  await expect(page.getByRole("button",{name:"Stapel drehen und loslassen"})).toBeDisabled();
  await page.waitForFunction(()=>window.__cityPictures?.ruhe,null,{timeout:45000});
  const afterReturn=await page.evaluate(()=>({...window.__stadtblock!,toy:window.__stadtblock!.toy!}));
  expect(afterReturn.toy.released).toBe(true);
  expect(afterReturn.toy.action).toBe("rotateAndRelease");
  expect(afterReturn.toy.settled).toBe(true);
  expect(afterReturn.toy.particleCells).toBe(0);
  const gripImages=await page.evaluate(()=>window.__cityPictures!);
  const gripFrames:typeof frames={};
  for(const name of ["vorher","gedreht","bewegung","ruhe"] as const){
    const shot=gripImages[name];
    expect(shot,`Greiferbild: ${name}`).toBeDefined();
    const png=Buffer.from(shot!.png,"base64");
    await writeFile(testInfo.outputPath("greifer-"+name+".png"),png);
    gripFrames[name]={sha256:createHash("sha256").update(png).digest("hex"),step:shot!.step,poses:shot!.poses};
  }
  expect(new Set(Object.values(gripFrames).map(f=>f.sha256)).size).toBe(4);
  expect(gripFrames.gedreht.step).toBe(0);
  expect(gripFrames.bewegung.step).toBeGreaterThan(0);
  expect(gripFrames.bewegung.step).toBeLessThan(gripFrames.ruhe.step);
  expect(gripFrames.ruhe.poses).not.toEqual(gripFrames.gedreht.poses);
  for (const p of gripFrames.gedreht.poses) {
    const upY=1-2*(p[3]**2+p[5]**2);
    expect(upY).toBeCloseTo(Math.SQRT1_2,3);
  }
  const orientations=gripFrames.ruhe.poses.map((end,i)=>{
    const start=gripFrames.gedreht.poses[i];
    const tilt=(p:number[])=>Math.acos(Math.max(-1,Math.min(1,1-2*(p[3]**2+p[5]**2))))*180/Math.PI;
    const dot=end.slice(3).reduce((sum,v,j)=>sum+v*start[j+3],0);
    return {instance:i,releaseTiltDegrees:tilt(start),restTiltDegrees:tilt(end),
      rotationAfterReleaseDegrees:2*Math.acos(Math.min(1,Math.abs(dot)))*180/Math.PI};
  });
  const gripSamples=afterReturn.stepSamples;
  expect(gripSamples.length).toBe(afterReturn.toy.step);
  expect(gripSamples.every((s,i)=>s.step===i+1 && [s.callMs,s.coreMs].every(ms=>Number.isFinite(ms)&&ms>=0))).toBe(true);
  await writeFile(testInfo.outputPath("greifer.json"),JSON.stringify({frames:gripFrames,orientations,settled:afterReturn,
    coreMs:summary(gripSamples.map(s=>s.coreMs)),wasmCallMs:summary(gripSamples.map(s=>s.callMs))},null,2));
  await expect(standing).toBeVisible();
  expect(afterReturn.toy.cells).toBe(original.toy.cells);
  expect(errors).toEqual([]);
  await writeFile(testInfo.outputPath("zurueck.json"),JSON.stringify({...restored,afterReturn},null,2));
});
