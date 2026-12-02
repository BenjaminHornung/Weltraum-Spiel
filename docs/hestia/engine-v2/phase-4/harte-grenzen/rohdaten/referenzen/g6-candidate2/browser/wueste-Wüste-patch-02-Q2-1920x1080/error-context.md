# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: wueste.spec.ts >> Wüste patch_02 Q2 1920x1080
- Location: tests\engine-v2\wueste.spec.ts:170:3

# Error details

```
TimeoutError: page.waitForFunction: Timeout 10000ms exceeded.
```

# Page snapshot

```yaml
- main [ref=e2]:
  - generic "Wüstenebene" [active] [ref=e3]
  - generic [ref=e4]:
    - heading "Wüstenebene" [level=1] [ref=e5]
    - button "Kugelexplosion" [ref=e6] [cursor=pointer]
    - paragraph [ref=e7]: WASD bewegen · Leertaste / Umschalt Höhe · Rechts ziehen dreht · X wechselt Modus · Linksklick ändert Gelände
    - status [ref=e8]: Stufe 2 · Ausgewogen
```

# Test source

```ts
  1   | import { expect, type Page } from "@playwright/test";
  2   | import { readFile, writeFile } from "node:fs/promises";
  3   | import { assertDarkCover, saveProductImage, test } from "./covered-page";
  4   | import { expectRx7900Xtx } from "./rx-adapter";
  5   | import site from "../../src/engine-v2/terrains/wueste-site.json" with { type: "json" };
  6   | import profileData from "../../src/engine-v2/terrains/wueste-profile.json" with { type: "json" };
  7   | import { parseTerrainProfile, loadTerrainProfileAssets, coreMaterialColumns } from "../../src/engine-v2/terrains/terrainProfile";
  8   | 
  9   | type Camera = keyof typeof site.cameras;
  10  | declare global {
  11  |   interface Window { __desertPhoto?: string; __desertLabels?: string }
  12  | }
  13  | 
  14  | // Read the actual one-shot visibility pass and the product canvas from the same RAF.
  15  | async function installPhotoProbe(page: Page) {
  16  |   await page.addInitScript(() => {
  17  |     const probeEncoders = new WeakSet<GPUCommandEncoder>();
  18  |     const buffers = new WeakMap<GPUBuffer, { width: number; height: number; stride: number }>();
  19  |     const pass = GPUCommandEncoder.prototype.beginRenderPass;
  20  |     GPUCommandEncoder.prototype.beginRenderPass = function(desc) {
  21  |       if (desc.label === "One-shot plant visibility") probeEncoders.add(this);
  22  |       return pass.call(this, desc);
  23  |     };
  24  |     const copy = GPUCommandEncoder.prototype.copyTextureToBuffer;
  25  |     let photoDue = false;
  26  |     GPUCommandEncoder.prototype.copyTextureToBuffer = function(source, target, size) {
  27  |       if (probeEncoders.has(this) && source.texture.format === "r32uint") {
  28  |         probeEncoders.delete(this);
  29  |         buffers.set(target.buffer, { width: source.texture.width, height: source.texture.height, stride: target.bytesPerRow! / 4 });
  30  |         photoDue = true;
  31  |       }
  32  |       return Reflect.apply(copy,this,[source,target,size]);
  33  |     };
  34  |     const getRange = GPUBuffer.prototype.getMappedRange;
  35  |     GPUBuffer.prototype.getMappedRange = function(...args) {
  36  |       const range = getRange.apply(this,args);
  37  |       const shape = buffers.get(this);
  38  |       if (!shape) return range;
  39  |       const words = new Uint32Array(range);
  40  |       const {width,height,stride} = shape;
  41  |       const image = new ImageData(width,height);
  42  |       for (let y=0;y<height;y++) for (let x=0;x<width;x++) {
  43  |         const id=words[y*stride+x], index=4*(y*width+x);
  44  |         const label=id === 0 ? 0 : id === 0xfffffffe ? 1 : 2;
  45  |         image.data[index]=image.data[index+1]=image.data[index+2]=label;
  46  |         image.data[index+3]=255;
  47  |       }
  48  |       const out=document.createElement("canvas");
  49  |       out.width=width; out.height=height;
  50  |       out.getContext("2d")!.putImageData(image,0,0);
  51  |       window.__desertLabels=out.toDataURL().split(",")[1];
  52  |       buffers.delete(this);
  53  |       return range;
  54  |     };
  55  |     const raf = window.requestAnimationFrame.bind(window);
  56  |     window.requestAnimationFrame = callback => raf(at => {
  57  |       callback(at);
  58  |       if (!photoDue) return;
  59  |       photoDue=false;
  60  |       const canvas=document.querySelector<HTMLCanvasElement>(".sprengplatz canvas[aria-label]")!;
  61  |       window.__desertPhoto=canvas.toDataURL().split(",")[1];
  62  |     });
  63  |   });
  64  | }
  65  | 
  66  | async function timing(page: Page, moving: boolean) {
  67  |   const start = await page.evaluate(() => {
  68  |     const p=window.__engineV2!;
  69  |     return { frame:p.frames.at(-1)!.frame, eye:p.cameraPosition };
  70  |   });
  71  |   if (moving) await page.keyboard.down("KeyW");
  72  |   try {
  73  |     await page.waitForFunction(first => window.__engineV2!.frames.filter(f=>f.frame>first && f.gpu).length>=100,
  74  |       start.frame, {polling:100,timeout:90_000});
  75  |   } finally { if (moving) await page.keyboard.up("KeyW"); }
  76  |   const sample = await page.evaluate(first => {
  77  |     const p=window.__engineV2!;
  78  |     const frames=p.frames.filter(f=>f.frame>first && f.gpu).slice(0,100);
  79  |     const steps=p.steps.filter(s=>s.endedAt>=frames[0].submittedAt && s.endedAt<=frames.at(-1)!.submittedAt).map(s=>({
  80  |       step:s.report.step,totalMs:s.report.totalMs,physicsMs:s.report.physicsMs,movingBodies:s.report.movingBodies
  81  |     }));
  82  |     return {frames:frames.map(f=>({frame:f.frame,step:f.step,at:f.submittedAt,cpuWorkMs:f.cpuWorkMs,
  83  |       cpuIntervalMs:f.cpuIntervalMs,completedAt:f.completedAt,gpu:f.gpu})),steps,eye:p.cameraPosition};
  84  |   },start.frame);
  85  |   expect(sample.frames).toHaveLength(100);
  86  |   expect(sample.steps.length).toBeGreaterThan(0);
  87  |   if (moving) expect(sample.eye).not.toEqual(start.eye);
  88  |   else expect(sample.eye).toEqual(start.eye);
  89  |   return { start,...sample };
  90  | }
  91  | 
  92  | async function inspectEdit(page: Page, path: (file:string)=>string) {
  93  |   const before=await saveProductImage(page,path("sand-vorher.png"));
  94  |   const position={x:960,y:785};
  95  |   await page.getByLabel(site.title,{exact:true}).click({position});
> 96  |   await page.waitForFunction(()=>window.__engineV2!.steps.some(s=>s.edits.includes("sphere")),undefined,{timeout:10_000});
      |              ^ TimeoutError: page.waitForFunction: Timeout 10000ms exceeded.
  97  |   await page.waitForFunction(()=>{
  98  |     const p=window.__engineV2!, s=p.steps.find(s=>s.edits.includes("sphere"))!;
  99  |     return p.frames.some(f=>f.step>=s.report.step+5 && f.completedAt!==undefined);
  100 |   });
  101 |   const after=await saveProductImage(page,path("sand-nachher.png"));
  102 |   const edit=await page.evaluate(()=>{
  103 |     const p=window.__engineV2!, s=p.steps.find(s=>s.edits.includes("sphere"))!;
  104 |     const shown=p.frames.find(f=>f.shown.some(update=>update.step===s.report.step));
  105 |     return {input:p.inputs.at(-1),core:s,frame:shown};
  106 |   });
  107 |   const profile=parseTerrainProfile(profileData);
  108 |   await loadTerrainProfileAssets(profile,async url=>new Uint8Array(await readFile(url)).buffer);
  109 |   const {offsets,runs}=coreMaterialColumns(profile);
  110 |   const cell=edit.input && "cell" in edit.input && edit.input.cell;
  111 |   expect(cell).toBeTruthy();
  112 |   const [x,y,z]=cell as [number,number,number];
  113 |   const column=x+512*z;
  114 |   const hitRun=runs.subarray(offsets[column],offsets[column+1]).find(run=>(run>>>8)>y);
  115 |   const material=hitRun===undefined?null:hitRun&255;
  116 |   const changed=await page.evaluate(async ({images,position})=>{
  117 |     const ctx=new OffscreenCanvas(120,120).getContext("2d")!;
  118 |     const read=async(src:string)=>{
  119 |       const img=new Image(); img.src="data:image/png;base64,"+src; await img.decode();
  120 |       ctx.drawImage(img,position.x-60,position.y-60,120,120,0,0,120,120);
  121 |       return ctx.getImageData(0,0,120,120).data;
  122 |     };
  123 |     const a=await read(images[0]),b=await read(images[1]);let count=0;
  124 |     for(let i=0;i<a.length;i+=4) if(Math.abs(a[i]-b[i])+Math.abs(a[i+1]-b[i+1])+Math.abs(a[i+2]-b[i+2])>24) count++;
  125 |     return count;
  126 |   },{images:[before.toString("base64"),after.toString("base64")],position});
  127 |   await writeFile(path("sand-eingriff.json"),JSON.stringify({position,material,changedPixels:changed,...edit},null,2));
  128 |   expect(material,"source voxel material at click").toBe(3);
  129 |   expect(edit.core.report.removedCells).toBeGreaterThan(0);
  130 |   expect(edit.core.changes.blocks).toBeGreaterThan(0);
  131 |   expect(edit.frame).toBeDefined();
  132 |   expect(changed).toBeGreaterThan(0);
  133 | }
  134 | 
  135 | async function inspectStillness(page: Page, path: (file:string)=>string) {
  136 |   await page.waitForFunction(()=> {
  137 |     const steps=window.__engineV2!.steps.slice(-40);
  138 |     return steps.length===40 && steps[0].report.step>=300 && steps.every(({report:r,changes:c})=>
  139 |       [r.movingBodies,r.activeBodies,r.maxPoseDeltaMmPerSecond,r.changedTerrainBlocks,r.generationPending,
  140 |        r.connectivityPending,r.impactPending,r.returnedBodies,r.returnTransfers.length,r.releaseQueueLength,
  141 |        c.blocks,c.createdBodies,c.removedBodies,c.particles].every(v=>v===0));
  142 |   },undefined,{timeout:60_000});
  143 |   const capture=()=>page.evaluate(async()=>{
  144 |     const png=await window.__coveredCanvasPng!(".sprengplatz canvas[aria-label]");
  145 |     const p=window.__engineV2!;
  146 |     return {png,frame:p.frames.at(-1)!.frame,step:p.frames.at(-1)!.step,eye:p.cameraPosition};
  147 |   });
  148 |   const {png:first,...a}=await capture();
  149 |   await page.waitForFunction(frame=>window.__engineV2!.frames.at(-1)!.frame>=frame+20,a.frame);
  150 |   const {png:last,...b}=await capture();
  151 |   const {steps,frames}=await page.evaluate(([start,end,first,last])=>{
  152 |     const p=window.__engineV2!;
  153 |     return {steps:p.steps.filter(s=>s.report.step>=start-39 && s.report.step<=end).map(({report:r,changes})=>({
  154 |       step:r.step,signals:[r.movingBodies,r.activeBodies,r.maxPoseDeltaMmPerSecond,r.changedTerrainBlocks,
  155 |         r.generationPending,r.connectivityPending,r.impactPending,r.returnedBodies,r.returnTransfers.length,r.releaseQueueLength],
  156 |       changes})),frames:p.frames.filter(f=>f.frame>=first && f.frame<=last).map(f=>({frame:f.frame,step:f.step,submittedAt:f.submittedAt}))};
  157 |   },[a.step,b.step,a.frame,b.frame]);
  158 |   await writeFile(path("ruhe-a.png"),Buffer.from(first,"base64"));
  159 |   await writeFile(path("ruhe-b.png"),Buffer.from(last,"base64"));
  160 |   await writeFile(path("ruhe.json"),JSON.stringify({a,b,signalNames:["movingBodies","activeBodies","maxPoseDeltaMmPerSecond",
  161 |     "changedTerrainBlocks","generationPending","connectivityPending","impactPending","returnedBodies","returnTransfers","releaseQueueLength"],steps,frames},null,2));
  162 |   expect(a.eye).toEqual(b.eye);
  163 |   expect(steps).toHaveLength(b.step-a.step+40);
  164 |   expect(steps.every(s=>[...s.signals,...Object.values(s.changes)].every(v=>v===0))).toBe(true);
  165 | }
  166 | 
  167 | for (const quality of [2,3]) for (const [width,height] of [[1152,768],[1920,1080],[3840,2160]]) for (const camera of Object.keys(site.cameras) as Camera[]) {
  168 |   const pictureCase=width===1152;
  169 |   if(!pictureCase && camera!=="patch_02") continue;
  170 |   test(`Wüste ${camera} Q${quality} ${width}x${height}`,async({page,browser},info)=>{
  171 |     test.skip(process.env.HESTIA_V2_WUESTE!=="1","Explicit desert measurement");
  172 |     test.setTimeout(180_000);
  173 |     expect(process.env.HESTIA_V2_DARK_COVER).toBe("1");
  174 |     await page.setViewportSize({width,height});
  175 |     if(pictureCase) await installPhotoProbe(page);
  176 |     const url=`/?engineV2=wueste&kamera=${camera}&qualitaet=${quality}&gpu=rx&measure=1&simd=1`;
  177 |     await page.goto(url);
  178 |     await expect(page.locator(".sprengplatz")).toHaveAttribute("data-state","ready",{timeout:75_000});
  179 |     await assertDarkCover(page);
  180 |     const p=await page.evaluate(()=>({adapter:window.__engineV2!.adapter,quality:window.__engineV2!.quality,eye:window.__engineV2!.cameraPosition}));
  181 |     expectRx7900Xtx(p.adapter);
  182 |     expect(p.quality?.effective).toBe(quality);
  183 |     expect(p.eye).toEqual(site.cameras[camera].eye);
  184 |     if(pictureCase){
  185 |       await page.waitForFunction(()=>window.__desertPhoto && window.__desertLabels && !!window.__engineV2!.lagoon?.plantVisibility);
  186 |       const capture=await page.evaluate(()=>({photo:window.__desertPhoto!,labels:window.__desertLabels!,
  187 |         visibility:window.__engineV2!.lagoon!.plantVisibility!}));
  188 |       const name=`${camera}-q${quality}`;
  189 |       await writeFile(info.outputPath(name+".png"),Buffer.from(capture.photo,"base64"));
  190 |       await writeFile(info.outputPath(name+"-labels.png"),Buffer.from(capture.labels,"base64"));
  191 |       await writeFile(info.outputPath("sichtbarkeit.json"),JSON.stringify(capture.visibility,null,2));
  192 |       expect(capture.visibility.complete).toBe(true);
  193 |     }
  194 |     if(!pictureCase){
  195 |       await page.waitForFunction(()=>window.__engineV2!.steps.length>=120);
  196 |       const canvas=page.getByLabel(site.title,{exact:true});
```