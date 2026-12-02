import { expect, type Page } from "@playwright/test";
import { readFile, writeFile } from "node:fs/promises";
import { assertDarkCover, saveProductImage, test } from "./covered-page";
import { expectRx7900Xtx } from "./rx-adapter";
import site from "../../src/engine-v2/terrains/wueste-site.json" with { type: "json" };
import profileData from "../../src/engine-v2/terrains/wueste-profile.json" with { type: "json" };
import { parseTerrainProfile, loadTerrainProfileAssets, coreMaterialColumns } from "../../src/engine-v2/terrains/terrainProfile";

type Camera = keyof typeof site.cameras;
declare global {
  interface Window { __desertPhoto?: string; __desertLabels?: string }
}

// Read the actual one-shot visibility pass and the product canvas from the same RAF.
async function installPhotoProbe(page: Page) {
  await page.addInitScript(() => {
    const probeEncoders = new WeakSet<GPUCommandEncoder>();
    const buffers = new WeakMap<GPUBuffer, { width: number; height: number; stride: number }>();
    const pass = GPUCommandEncoder.prototype.beginRenderPass;
    GPUCommandEncoder.prototype.beginRenderPass = function(desc) {
      if (desc.label === "One-shot plant visibility") probeEncoders.add(this);
      return pass.call(this, desc);
    };
    const copy = GPUCommandEncoder.prototype.copyTextureToBuffer;
    let photoDue = false;
    GPUCommandEncoder.prototype.copyTextureToBuffer = function(source, target, size) {
      if (probeEncoders.has(this) && source.texture.format === "r32uint") {
        probeEncoders.delete(this);
        buffers.set(target.buffer, { width: source.texture.width, height: source.texture.height, stride: target.bytesPerRow! / 4 });
        photoDue = true;
      }
      return Reflect.apply(copy,this,[source,target,size]);
    };
    const getRange = GPUBuffer.prototype.getMappedRange;
    GPUBuffer.prototype.getMappedRange = function(...args) {
      const range = getRange.apply(this,args);
      const shape = buffers.get(this);
      if (!shape) return range;
      const words = new Uint32Array(range);
      const {width,height,stride} = shape;
      const image = new ImageData(width,height);
      for (let y=0;y<height;y++) for (let x=0;x<width;x++) {
        const id=words[y*stride+x], index=4*(y*width+x);
        const label=id === 0 ? 0 : id === 0xfffffffe ? 1 : 2;
        image.data[index]=image.data[index+1]=image.data[index+2]=label;
        image.data[index+3]=255;
      }
      const out=document.createElement("canvas");
      out.width=width; out.height=height;
      out.getContext("2d")!.putImageData(image,0,0);
      window.__desertLabels=out.toDataURL().split(",")[1];
      buffers.delete(this);
      return range;
    };
    const raf = window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame = callback => raf(at => {
      callback(at);
      if (!photoDue) return;
      photoDue=false;
      const canvas=document.querySelector<HTMLCanvasElement>(".sprengplatz canvas[aria-label]")!;
      window.__desertPhoto=canvas.toDataURL().split(",")[1];
    });
  });
}

async function timing(page: Page, moving: boolean) {
  const start = await page.evaluate(() => {
    const p=window.__engineV2!;
    return { frame:p.frames.at(-1)!.frame, eye:p.cameraPosition };
  });
  if (moving) await page.keyboard.down("KeyW");
  try {
    await page.waitForFunction(first => window.__engineV2!.frames.filter(f=>f.frame>first && f.gpu).length>=100,
      start.frame, {polling:100,timeout:90_000});
  } finally { if (moving) await page.keyboard.up("KeyW"); }
  const sample = await page.evaluate(first => {
    const p=window.__engineV2!;
    const frames=p.frames.filter(f=>f.frame>first && f.gpu).slice(0,100);
    const steps=p.steps.filter(s=>s.endedAt>=frames[0].submittedAt && s.endedAt<=frames.at(-1)!.submittedAt).map(s=>({
      step:s.report.step,totalMs:s.report.totalMs,physicsMs:s.report.physicsMs,movingBodies:s.report.movingBodies
    }));
    return {frames:frames.map(f=>({frame:f.frame,step:f.step,at:f.submittedAt,cpuWorkMs:f.cpuWorkMs,
      cpuIntervalMs:f.cpuIntervalMs,completedAt:f.completedAt,gpu:f.gpu})),steps,eye:p.cameraPosition};
  },start.frame);
  expect(sample.frames).toHaveLength(100);
  expect(sample.steps.length).toBeGreaterThan(0);
  if (moving) expect(sample.eye).not.toEqual(start.eye);
  else expect(sample.eye).toEqual(start.eye);
  return { start,...sample };
}

async function inspectEdit(page: Page, path: (file:string)=>string) {
  const before=await saveProductImage(page,path("sand-vorher.png"));
  const position={x:960,y:785};
  await page.getByLabel(site.title,{exact:true}).click({position});
  await page.waitForFunction(()=>window.__engineV2!.steps.some(s=>s.edits.includes("sphere")),undefined,{timeout:10_000});
  await page.waitForFunction(()=>{
    const p=window.__engineV2!;
    const complete=p.steps.find(({report:r})=>r.directRemovedCellsTotal>0 && r.editsWaiting===0 && r.editsInProgress===0);
    return complete && p.frames.some(f=>f.step>=complete.report.step+5 && f.completedAt!==undefined);
  });
  const after=await saveProductImage(page,path("sand-nachher.png"));
  const edit=await page.evaluate(()=>{
    const p=window.__engineV2!, offered=p.steps.find(s=>s.edits.includes("sphere"))!;
    const applied=p.steps.filter(({report:r})=>r.step>=offered.report.step && r.removedCells>0);
    const first=applied[0].report.step, last=applied.at(-1)!.report.step;
    const shown=p.frames.find(f=>f.shown.some(update=>update.step>=first && update.step<=last));
    return {input:p.inputs.at(-1),core:offered,frame:shown,
      application:{firstStep:first,lastStep:last,removed:applied.at(-1)!.report.directRemovedCellsTotal,
        blocks:applied.reduce((sum,s)=>sum+s.changes.blocks,0)}};
  });
  const profile=parseTerrainProfile(profileData);
  await loadTerrainProfileAssets(profile,async url=>new Uint8Array(await readFile(url)).buffer);
  const {offsets,runs}=coreMaterialColumns(profile);
  const cell=edit.input && "cell" in edit.input && edit.input.cell;
  expect(cell).toBeTruthy();
  const [x,y,z]=cell as [number,number,number];
  const column=x+512*z;
  const hitRun=runs.subarray(offsets[column],offsets[column+1]).find(run=>(run>>>8)>y);
  const material=hitRun===undefined?null:hitRun&255;
  const changed=await page.evaluate(async ({images,position})=>{
    const ctx=new OffscreenCanvas(120,120).getContext("2d")!;
    const read=async(src:string)=>{
      const img=new Image(); img.src="data:image/png;base64,"+src; await img.decode();
      ctx.drawImage(img,position.x-60,position.y-60,120,120,0,0,120,120);
      return ctx.getImageData(0,0,120,120).data;
    };
    const a=await read(images[0]),b=await read(images[1]);let count=0;
    for(let i=0;i<a.length;i+=4) if(Math.abs(a[i]-b[i])+Math.abs(a[i+1]-b[i+1])+Math.abs(a[i+2]-b[i+2])>24) count++;
    return count;
  },{images:[before.toString("base64"),after.toString("base64")],position});
  await writeFile(path("sand-eingriff.json"),JSON.stringify({position,material,changedPixels:changed,...edit},null,2));
  expect(material,"source voxel material at click").toBe(3);
  expect(cell).toEqual([213,41,180]);
  expect(edit.application.removed).toBe(6213);
  expect(edit.application.blocks).toBeGreaterThan(0);
  expect(edit.frame).toBeDefined();
  expect(changed).toBeGreaterThan(0);
}

async function inspectStillness(page: Page, path: (file:string)=>string) {
  await page.waitForFunction(()=> {
    const steps=window.__engineV2!.steps.slice(-40);
    return steps.length===40 && steps[0].report.step>=300 && steps.every(({report:r,changes:c})=>
      [r.movingBodies,r.activeBodies,r.maxPoseDeltaMmPerSecond,r.changedTerrainBlocks,r.generationPending,
       r.connectivityPending,r.impactPending,r.returnedBodies,r.returnTransfers.length,r.releaseQueueLength,
       c.blocks,c.createdBodies,c.removedBodies,c.particles].every(v=>v===0));
  },undefined,{timeout:60_000});
  const capture=()=>page.evaluate(async()=>{
    const png=await window.__coveredCanvasPng!(".sprengplatz canvas[aria-label]");
    const p=window.__engineV2!;
    return {png,frame:p.frames.at(-1)!.frame,step:p.frames.at(-1)!.step,eye:p.cameraPosition};
  });
  const {png:first,...a}=await capture();
  await page.waitForFunction(frame=>window.__engineV2!.frames.at(-1)!.frame>=frame+20,a.frame);
  const {png:last,...b}=await capture();
  const {steps,frames}=await page.evaluate(([start,end,first,last])=>{
    const p=window.__engineV2!;
    return {steps:p.steps.filter(s=>s.report.step>=start-39 && s.report.step<=end).map(({report:r,changes})=>({
      step:r.step,signals:[r.movingBodies,r.activeBodies,r.maxPoseDeltaMmPerSecond,r.changedTerrainBlocks,
        r.generationPending,r.connectivityPending,r.impactPending,r.returnedBodies,r.returnTransfers.length,r.releaseQueueLength],
      changes})),frames:p.frames.filter(f=>f.frame>=first && f.frame<=last).map(f=>({frame:f.frame,step:f.step,submittedAt:f.submittedAt}))};
  },[a.step,b.step,a.frame,b.frame]);
  await writeFile(path("ruhe-a.png"),Buffer.from(first,"base64"));
  await writeFile(path("ruhe-b.png"),Buffer.from(last,"base64"));
  await writeFile(path("ruhe.json"),JSON.stringify({a,b,signalNames:["movingBodies","activeBodies","maxPoseDeltaMmPerSecond",
    "changedTerrainBlocks","generationPending","connectivityPending","impactPending","returnedBodies","returnTransfers","releaseQueueLength"],steps,frames},null,2));
  expect(a.eye).toEqual(b.eye);
  expect(steps).toHaveLength(b.step-a.step+40);
  expect(steps.every(s=>[...s.signals,...Object.values(s.changes)].every(v=>v===0))).toBe(true);
}

for (const quality of [2,3]) for (const [width,height] of [[1152,768],[1920,1080],[3840,2160]]) for (const camera of Object.keys(site.cameras) as Camera[]) {
  const pictureCase=width===1152;
  if(!pictureCase && camera!=="patch_02") continue;
  test(`Wüste ${camera} Q${quality} ${width}x${height}`,async({page,browser},info)=>{
    test.skip(process.env.HESTIA_V2_WUESTE!=="1","Explicit desert measurement");
    test.setTimeout(180_000);
    expect(process.env.HESTIA_V2_DARK_COVER).toBe("1");
    await page.setViewportSize({width,height});
    if(pictureCase) await installPhotoProbe(page);
    const url=`/?engineV2=wueste&kamera=${camera}&qualitaet=${quality}&gpu=rx&measure=1&simd=1`;
    await page.goto(url);
    await expect(page.locator(".sprengplatz")).toHaveAttribute("data-state","ready",{timeout:75_000});
    await assertDarkCover(page);
    const p=await page.evaluate(()=>({adapter:window.__engineV2!.adapter,quality:window.__engineV2!.quality,eye:window.__engineV2!.cameraPosition}));
    expectRx7900Xtx(p.adapter);
    expect(p.quality?.effective).toBe(quality);
    expect(p.eye).toEqual(site.cameras[camera].eye);
    if(pictureCase){
      await page.waitForFunction(()=>window.__desertPhoto && window.__desertLabels && !!window.__engineV2!.lagoon?.plantVisibility);
      const capture=await page.evaluate(()=>({photo:window.__desertPhoto!,labels:window.__desertLabels!,
        visibility:window.__engineV2!.lagoon!.plantVisibility!}));
      const name=`${camera}-q${quality}`;
      await writeFile(info.outputPath(name+".png"),Buffer.from(capture.photo,"base64"));
      await writeFile(info.outputPath(name+"-labels.png"),Buffer.from(capture.labels,"base64"));
      await writeFile(info.outputPath("sichtbarkeit.json"),JSON.stringify(capture.visibility,null,2));
      expect(capture.visibility.complete).toBe(true);
    }
    if(!pictureCase){
      await page.waitForFunction(()=>window.__engineV2!.steps.length>=120);
      const canvas=page.getByLabel(site.title,{exact:true});
      await canvas.focus();
      const fixed=await timing(page,false);
      const travel=await timing(page,true);
      await writeFile(info.outputPath("zeiten.json"),JSON.stringify({url,browser:browser.version(),...p,width,height,quality,fixed,travel},null,2));
      if(quality===2 && width===1920){
        await page.reload();
        await expect(page.locator(".sprengplatz")).toHaveAttribute("data-state","ready",{timeout:75_000});
        await page.waitForFunction(()=>window.__engineV2!.steps.length>=120);
        await inspectStillness(page,file=>info.outputPath(file));
        await inspectEdit(page,file=>info.outputPath(file));
      }
    }
    await assertDarkCover(page);
  });
}
