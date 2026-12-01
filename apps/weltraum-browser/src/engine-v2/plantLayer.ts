// Far terrain and plants stay fixed across near-terrain changes. Their G-buffer
// stays valid while the camera and viewport stay fixed.
// Replaying its depth against today's terrain still reveals plants behind a new hole.
export async function createPlantLayer(device:GPUDevice, positionFormat:GPUTextureFormat,
  normalFormat:GPUTextureFormat,planeFormat:GPUTextureFormat,depthFormat:GPUTextureFormat) {
  const shader=device.createShaderModule({code:/* wgsl */ `
@group(0) @binding(0) var plantPositions:texture_2d<f32>;
@group(0) @binding(1) var plantNormals:texture_2d<f32>;
@group(0) @binding(2) var plantPlanes:texture_2d<f32>;
@group(0) @binding(3) var plantDepth:texture_depth_2d;
@vertex fn screen(@builtin(vertex_index) i:u32)->@builtin(position) vec4f {
  let corners=array<vec2f,3>(vec2f(-1,-1),vec2f(3,-1),vec2f(-1,3));
  return vec4f(corners[i],0,1);
}
struct Pixel {
  @location(0) point:vec4f,
  @location(1) normal:vec4f,
  @location(2) plane:f32,
  @builtin(frag_depth) depth:f32,
}
@fragment fn restore(@builtin(position) coord:vec4f)->Pixel {
  let xy=vec2i(coord.xy);
  let p=textureLoad(plantPositions,xy,0);
  let depth=textureLoad(plantDepth,xy,0);
  if(depth>=1.){discard;}
  return Pixel(p,textureLoad(plantNormals,xy,0),textureLoad(plantPlanes,xy,0).x,depth);
}`});
  const layout=device.createBindGroupLayout({entries:[
    {binding:0,visibility:GPUShaderStage.FRAGMENT,texture:{sampleType:"unfilterable-float"}},
    {binding:1,visibility:GPUShaderStage.FRAGMENT,texture:{sampleType:"unfilterable-float"}},
    {binding:2,visibility:GPUShaderStage.FRAGMENT,texture:{sampleType:"unfilterable-float"}},
    {binding:3,visibility:GPUShaderStage.FRAGMENT,texture:{sampleType:"depth"}},
  ]});
  const pipeline=await device.createRenderPipelineAsync({
    label:"Depth-tested plant layer",
    layout:device.createPipelineLayout({bindGroupLayouts:[layout]}),
    vertex:{module:shader,entryPoint:"screen"},
    fragment:{module:shader,entryPoint:"restore",targets:[{format:positionFormat},{format:normalFormat},{format:planeFormat}]},
    depthStencil:{format:depthFormat,depthWriteEnabled:true,depthCompare:"less"},
  });
  let targets:GPUTexture[]=[],views:GPUTextureView[]=[],group:GPUBindGroup|undefined;
  let previousView="", cachedView="";
  function prepare(encoder:GPUCommandEncoder, cameraKey:string,width:number,height:number,
    draw:(pass:GPURenderPassEncoder)=>void,start?:GPURenderPassTimestampWrites) {
    if(cameraKey!==previousView) {
      previousView=cameraKey;
      cachedView="";
      return "direct";
    }
    if(cachedView===cameraKey) return "cached";
    if(targets[0]?.width!==width || targets[0]?.height!==height) {
      for(const texture of targets) texture.destroy();
      targets=[positionFormat,normalFormat,planeFormat,depthFormat].map(format=>device.createTexture({
        size:[width,height],format,usage:GPUTextureUsage.RENDER_ATTACHMENT|GPUTextureUsage.TEXTURE_BINDING}));
      views=targets.map(texture=>texture.createView());
      group=device.createBindGroup({layout,entries:views.map((resource,binding)=>({binding,resource}))});
    }
    const pass=encoder.beginRenderPass({label:"Build stationary plant layer",timestampWrites:start,
      colorAttachments:views.slice(0,3).map((view,i)=>({view,loadOp:"clear",storeOp:"store",
        clearValue:{r:i===2?-1e30:0,g:0,b:0,a:0}})),
      depthStencilAttachment:{view:views[3],depthClearValue:1,depthLoadOp:"clear",depthStoreOp:"store"}});
    draw(pass);pass.end();cachedView=cameraKey;
    return "built";
  }
  return {canReuseView:(cameraKey:string)=>cameraKey===previousView,prepare,restore(pass:GPURenderPassEncoder){
    pass.setPipeline(pipeline);pass.setBindGroup(0,group!);pass.draw(3);
  },get bytes(){return targets.length ? targets[0].width*targets[0].height*32 : 0;}};
}
