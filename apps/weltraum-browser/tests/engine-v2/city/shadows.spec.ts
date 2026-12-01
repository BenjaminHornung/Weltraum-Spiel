import { test, expect } from "@playwright/test";
import { writeFile } from "node:fs/promises";

type Capture = {width:number;height:number;floor:string;shadow:string;overrides:number;box:number[]};
declare global { interface Window { __readCityLight?: (near:boolean)=>Promise<Capture> } }

test("Stadt und Kisten werfen messbare Schatten auf den Boden",async({page},testInfo)=>{
  await page.addInitScript(()=>{
    const disabled=new URLSearchParams(location.search).get("shadowControl");
    let device:GPUDevice, position:GPUTexture, light:GPUTexture, overrides=0;
    const views=new WeakMap<GPUTextureView,GPUTexture>();
    const create=GPUDevice.prototype.createTexture;
    GPUDevice.prototype.createTexture=function(desc){
      const observed=desc.format==="r32uint" || desc.label==="Raw surface positions";
      const result=create.call(this,observed?{...desc,usage:desc.usage | GPUTextureUsage.COPY_SRC}:desc);
      if(desc.label==="Raw surface positions"){position=result;device=this;}
      return result;
    };
    const makeView=GPUTexture.prototype.createView;
    GPUTexture.prototype.createView=function(desc){
      const v=makeView.call(this,desc);views.set(v,this);return v;
    };
    const begin=GPUCommandEncoder.prototype.beginRenderPass;
    GPUCommandEncoder.prototype.beginRenderPass=function(desc){
      const first=Array.from(desc.colorAttachments)[0]?.view;
      const texture=first instanceof GPUTexture?first:first&&views.get(first);
      if(texture?.format==="r32uint") light=texture;
      return begin.call(this,desc);
    };
    const pipeline=GPUDevice.prototype.createRenderPipelineAsync;
    GPUDevice.prototype.createRenderPipelineAsync=function(desc){
      if ((disabled==="traceBodies" || disabled==="traceTerrain") && desc.fragment &&
          ["halfLight","compose"].includes(desc.fragment.entryPoint??"")){
        overrides++;
        desc={...desc,fragment:{...desc.fragment,constants:{...desc.fragment.constants,[disabled]:0}}};
      }
      return pipeline.call(this,desc);
    };
    window.__readCityLight=async near=>{
      const encoder=device.createCommandEncoder();
      const copy=(source:GPUTexture,bpp:number)=>{
        const row=Math.ceil(source.width*bpp/256)*256;
        const buffer=device.createBuffer({size:row*source.height,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ});
        encoder.copyTextureToBuffer({texture:source},{buffer,bytesPerRow:row},[source.width,source.height]);
        return {buffer,row};
      };
      const p=copy(position,16),l=copy(light,4);
      device.queue.submit([encoder.finish()]);
      try{
        await Promise.all([p.buffer.mapAsync(GPUMapMode.READ),l.buffer.mapAsync(GPUMapMode.READ)]);
        const coords=new Float32Array(p.buffer.getMappedRange()), words=new Uint32Array(l.buffer.getMappedRange());
        const {width,height}=position;
        if(light.width*2!==width || light.height*2!==height) throw Error("Unexpected city light stride");
        const floor=new Uint8Array(Math.ceil(width*height/8)), shadow=new Uint8Array(floor.length);
        const box=near?[45.5,62.5,47,60]:[0,64,0,64];
        for(let y=0;y<height;y++)for(let x=0;x<width;x++){
          const i=y*(p.row/4)+x*4;
          if(!coords[i+3] || Math.abs(coords[i+1]-1.25)>.0005 || coords[i]<box[0] || coords[i]>box[1] ||
             coords[i+2]<box[2] || coords[i+2]>box[3]) continue;
          const bits=words[(y>>1)*(l.row/4)+(x>>1)], slot=(bits >> (5*((x&1)+2*(y&1)))) & 31;
          if(!(slot&16)) continue;
          const n=y*width+x;
          floor[n>>3]|=1<<(n&7);
          if(!(slot&8))shadow[n>>3]|=1<<(n&7);
        }
        function encode(data:Uint8Array){let b="";for(let i=0;i<data.length;i+=4096)b+=String.fromCharCode(...data.subarray(i,i+4096));return btoa(b);}
        return {width,height,floor:encode(floor),shadow:encode(shadow),overrides,box};
      }finally{p.buffer.destroy();l.buffer.destroy();}
    };
  });
  async function read(near:boolean,control="normal"){
    await page.goto("/?engineV2=stadtblock&measure=1&simd=1&greifer=1"+"&shadowControl="+control);
    await page.waitForFunction(()=>window.__stadtblock?.renderedCamera==="overview" && window.__stadtblock.frames>5);
    if(near){
      await page.getByRole("button",{name:"Container ansehen"}).click();
      const start=await page.evaluate(()=>window.__stadtblock!.frames);
      await page.waitForFunction(base=>window.__stadtblock?.renderedCamera==="container" && window.__stadtblock.frames>base+5,start);
    }
    return page.evaluate(near=>window.__readCityLight!(near),near);
  }
  const results=[];
  // The overview without the container exhibit now runs on the normal engine route and has no static city light to compare.
  for(const near of [true]){
    const mode=near?"traceBodies":"traceTerrain";
    const normal=await read(near), control=await read(near,mode);
    const [f0,f1,s0,s1]=[normal.floor,control.floor,normal.shadow,control.shadow].map(s=>Buffer.from(s,"base64"));
    let common=0, becameLit=0, becameDark=0;let example:number[]|null=null;
    for(let n=0;n<normal.width*normal.height;n++){
      const bit=1<<(n&7),i=n>>3;
      if(!(f0[i]&f1[i]&bit))continue;
      common++;
      if((s0[i]&bit)&&!(s1[i]&bit)){becameLit++;example??=[n%normal.width,Math.floor(n/normal.width)];}
      if(!(s0[i]&bit)&&(s1[i]&bit))becameDark++;
    }
    results.push({mode,eye:near?"container":"overview",floorY:1.25,worldXZ:normal.box,common,becameLit,becameDark,example,
      overrides:control.overrides});
    await writeFile(testInfo.outputPath("schatten.json"),JSON.stringify(results,null,2));
    expect(normal.overrides).toBe(0);
    expect(control.overrides).toBe(2);
    expect(common).toBeGreaterThan(0);
    expect(becameLit).toBeGreaterThan(0);
    expect(becameDark).toBe(0);
  }
});
