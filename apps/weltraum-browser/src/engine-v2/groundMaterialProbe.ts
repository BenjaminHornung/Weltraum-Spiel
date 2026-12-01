// Measure the dominant material on exposed, above-water terrain samples of the
// real G-buffer. One sample per 4 x 4 pixels, once, outside frame timestamps.
export interface GroundMaterialSample { role:string; count:number; exampleX:number; exampleY:number }

export const groundMaterialProbeShader = /* wgsl */ `
@fragment fn groundMaterialId(@builtin(position) pixel:vec4f)->@location(0) u32 {
  let xy=min(vec2i(pixel.xy)*4+2,vec2i(frame.screen.xy)-1);
  let p=textureLoad(positions,xy,0);
  let surface=textureLoad(normals,xy,0);
  if(p.w==0. || surface.w>=8. || p.y<seaLevel){return 0u;}
  return groundColor(p.xyz,surface.xyz,vegetationMask(p.xyz).g).kind;
}`;

export const blockMaterialProbeShader = /* wgsl */ `
@fragment fn groundMaterialId(@builtin(position) pixel:vec4f)->@location(0) u32 {
  let xy=min(vec2i(pixel.xy)*4+2,vec2i(frame.screen.xy)-1);
  let p=textureLoad(positions,xy,0);
  let surface=textureLoad(normals,xy,0);
  if(p.w==0. || surface.w>=8.){return 0u;}
  return blockSurface(visibleMaterial(p.xyz,surface.xyz,surface.w)).kind;
}`;

export async function createGroundMaterialProbe(device:GPUDevice,module:GPUShaderModule,layout:GPUPipelineLayout,
    blockNames?: Record<string, string>) {
  const pipeline=await device.createRenderPipelineAsync({layout,vertex:{module,entryPoint:"fullScreen"},
    fragment:{module,entryPoint:"groundMaterialId",targets:[{format:"r32uint"}]}});
  return (encoder:GPUCommandEncoder,width:number,height:number,group:GPUBindGroup)=>{
    const w=Math.ceil(width/4), h=Math.ceil(height/4), stride=Math.ceil(w/64)*64;
    const texture=device.createTexture({size:[w,h],format:"r32uint",usage:GPUTextureUsage.RENDER_ATTACHMENT|GPUTextureUsage.COPY_SRC});
    const data=device.createBuffer({size:stride*h*4,usage:GPUBufferUsage.MAP_READ|GPUBufferUsage.COPY_DST});
    const pass=encoder.beginRenderPass({colorAttachments:[{view:texture.createView(),loadOp:"clear",storeOp:"store"}]});
    pass.setPipeline(pipeline);pass.setBindGroup(0,group);pass.draw(3);pass.end();
    encoder.copyTextureToBuffer({texture},{buffer:data,bytesPerRow:stride*4},[w,h]);
    return async ()=>{
      try {
        await data.mapAsync(GPUMapMode.READ);
        const ids=new Uint32Array(data.getMappedRange());
        const roles=blockNames ? ["other"] : ["other","sand","rock","vegetated","wetRock"];
        for(const [id, name] of Object.entries(blockNames ?? {})) roles[Number(id)]=name;
        const samples:GroundMaterialSample[]=roles.map(role=>({role,count:0,exampleX:0,exampleY:0}));
        const best=roles.map(()=>-1);
        for(let y=0;y<h;y++) for(let x=0;x<w;x++){
          const id=ids[y*stride+x]; samples[id].count++;
          if(!id || x<2 || y<2 || x>=w-2 || y>=h-2) continue;
          let score=0;
          for(let j=-2;j<=2;j++) for(let i=-2;i<=2;i++) {
            if(ids[(y+j)*stride+x+i]===id) score++;
          }
          // Prefer contiguous visible material, then the nearest foreground sample.
          const rank=score*(h+1)+y;
          if(rank>best[id]) {best[id]=rank;samples[id].exampleX=4*x+2;samples[id].exampleY=4*y+2;}
        }
        return samples.slice(1).filter(Boolean);
      } finally {data.destroy();texture.destroy();}
    };
  };
}
