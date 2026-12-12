// World-space cascades per solar minute. Projecting onto y=0 keeps both
// the camera pass and the shadow caster pass in the same metre coordinates.
import { windPosition } from "./umwelt/windPlants";
const spans = [160, 640, 3584];
const localSpan = 160;
const mapCenter = 32;
const heightTop = 512;
const heightRange = 640;

export const shadowCoordinates = /* wgsl */ `
fn projectedXZ(p: vec3f, sun: vec3f) -> vec2f {
  return p.xz - p.y * sun.xz / sun.y;
}
fn atlasUV(xz: vec2f, span: f32) -> vec2f {
  return (xz - vec2f(${mapCenter}.0)) / span + .5;
}
fn mapDepth(y: f32) -> f32 { return (${heightTop}.0 - y) / ${heightRange}.0; }
`;

export function landscapeShadowSampling(reduced: boolean) {
  return /* wgsl */ `
@group(0) @binding(14) var occluders: texture_depth_2d_array;
@group(0) @binding(15) var shadowFilter: sampler_comparison;
const cascadeSpans = array<f32,3>(${spans.map(n=>n.toFixed(1)).join(",")});
fn cascadeAt(xz: vec2f) -> i32 {
  let edge=max(abs(xz.x-${mapCenter}.),abs(xz.y-${mapCenter}.));
  if(edge<${spans[0]*.48}){return 0;}
  if(edge<${spans[1]*.48}){return 1;}
  return 2;
}
fn insideMap(uv:vec2f)->bool {return all(uv>vec2f(0)) && all(uv<vec2f(1));}
fn sunVisibility(p:vec3f,n:vec3f) -> f32 {
  let xz=projectedXZ(p,frame.sun.xyz);
  let layer=cascadeAt(xz);
  let texel=cascadeSpans[layer]/f32(textureDimensions(occluders).x);
  let receiver=p+n*(texel*.65+.025);
  let uv=atlasUV(projectedXZ(receiver,frame.sun.xyz),cascadeSpans[layer]);
  let referenceDepth=mapDepth(receiver.y+texel*.26);
  var visibility=textureSampleCompareLevel(occluders,shadowFilter,uv,layer,referenceDepth);
  let localUV=atlasUV(projectedXZ(receiver,frame.sun.xyz),${localSpan}.0);
  if(insideMap(localUV)){
    visibility=min(visibility,textureSampleCompareLevel(occluders,shadowFilter,localUV,3,referenceDepth));
  }
  return visibility;
}
fn columnTop(xz:vec2f,layer:i32)->f32 {
  let size=vec2i(textureDimensions(occluders));
  let uv=atlasUV(xz,cascadeSpans[layer]);
  let cell=clamp(vec2i(uv*vec2f(size)),vec2i(0),size-1);
  var depth=textureLoad(occluders,cell,layer+4,0);
  let localUV=atlasUV(xz,${localSpan}.0);
  if(insideMap(localUV)){
    depth=min(depth,textureLoad(occluders,vec2i(localUV*vec2f(size)),7,0));
  }
  return ${heightTop}.0-depth*${heightRange}.0;
}
fn landscapeAmbient(p:vec3f,n:vec3f,ledgeWeight:f32) -> f32 {
  let layer=cascadeAt(p.xz);
  let texel=cascadeSpans[layer]/f32(textureDimensions(occluders).x);
  let directions=array<vec2f,8>(vec2f(1,0),vec2f(0,1),vec2f(-1,0),vec2f(0,-1),
      vec2f(.707,.707),vec2f(-.707,.707),vec2f(-.707,-.707),vec2f(.707,-.707));
  var blocked=0.; var weight=0.;
  for(var i=0;i<${reduced?4:8};i++){
    let dir=directions[i]; let w=clamp(.55+dot(n.xz,dir),0.,1.);
    let radius=max(1.2,texel*1.8)*select(1.,3.,i>=4);
    let height=columnTop(p.xz+dir*radius,layer)-p.y-.20;
    // A locally planar slope should see the sky above its own tangent plane.
    let tangentRise=-dot(n.xz,dir)*radius/max(n.y,.35);
    var slope=max(0.,height-max(0.,tangentRise))/radius;
    if(ledgeWeight>0. && i<4 && w>0.) {
      // Include the horizon cast by the adjacent ledge in this azimuth.
      let reach=max(.25,texel*2.);
      let receiver=p+n*.04;
      let rise=columnTop(receiver.xz+dir*reach,layer)-receiver.y;
      let tangent=max(0.,-dot(n.xz,dir)*reach/max(n.y,.35));
      slope=mix(slope,max(slope,(rise-tangent)/reach),ledgeWeight);
    }
    blocked+=w*slope*inverseSqrt(1.+slope*slope);weight+=w;
  }
  return 1.-.77*blocked/max(.01,weight);
}
`;
}

export async function createLandscapeShadows(device: GPUDevice, size: number, sun: readonly number[],
  geometryLayout: GPUVertexBufferLayout[], plantLayout: GPUVertexBufferLayout[], timed: boolean,
  drawStatic: (pass: GPURenderPassEncoder, plants: boolean, local?:boolean) => void) {
  const texture = device.createTexture({label:"Landscape sun and sky occluders",size:[size,size,8],
    format:"depth24plus",usage:GPUTextureUsage.RENDER_ATTACHMENT|GPUTextureUsage.TEXTURE_BINDING});
  const shader = device.createShaderModule({code:shadowCoordinates + /* wgsl */ `
struct MapInfo { sun:vec4f, mode:vec4f }
@group(0) @binding(0) var<uniform> info: MapInfo;
fn project(p:vec3f)->vec4f {
  let xz=select(p.xz,projectedXZ(p,info.sun.xyz),info.mode.y==0.);
  let uv=atlasUV(xz,info.mode.x);
  return vec4f(uv.x*2.-1.,1.-uv.y*2.,mapDepth(p.y),1.);
}
@vertex fn terrainDepth(@builtin(vertex_index) vertex:u32,@location(0) o:vec4f,@location(1) size:vec2f)->@builtin(position) vec4f {
  let corners=array<vec2f,6>(vec2f(0,0),vec2f(1,0),vec2f(0,1),vec2f(0,1),vec2f(1,0),vec2f(1,1));
  let axis=u32(o.w)/2u;
  let uv=corners[select(5u-vertex,vertex,u32(o.w)%2u==1u)]*size;
  var p=o.xyz; p[(axis+1u)%3u]+=uv.x;p[(axis+2u)%3u]+=uv.y;
  return project(p);
}
${windPosition}
@vertex fn plantDepth(@location(0) local:vec4f,@location(1) origin:vec4f,@location(2) rot:vec2f)->@builtin(position) vec4f {
  return project(plantPoint(local,origin,rot));
}`});
  const layout=device.createBindGroupLayout({entries:[{binding:0,visibility:GPUShaderStage.VERTEX,buffer:{}}]});
  const pipeLayout=device.createPipelineLayout({bindGroupLayouts:[layout]});
  const pipeline=(entryPoint:string,buffers:GPUVertexBufferLayout[])=>device.createRenderPipelineAsync({
    layout:pipeLayout,vertex:{module:shader,entryPoint,buffers},depthStencil:{format:"depth24plus",depthWriteEnabled:true,depthCompare:"less"}});
  const [terrainPipeline,plantPipeline]=await Promise.all([pipeline("terrainDepth",geometryLayout),pipeline("plantDepth",plantLayout)]);
  const views=Array.from({length:8},(_,layer)=>texture.createView({dimension:"2d",baseArrayLayer:layer,arrayLayerCount:1}));
  const info: GPUBuffer[]=[];
  const groups=views.map((_,i)=>{
    const buffer=device.createBuffer({size:32,usage:GPUBufferUsage.UNIFORM|GPUBufferUsage.COPY_DST});
    info.push(buffer);
    device.queue.writeBuffer(buffer,0,new Float32Array([...sun,0,spans[i%4]??localSpan,i>=4?1:0,0,0]));
    return device.createBindGroup({layout,entries:[{binding:0,resource:{buffer}}]});
  });
  function begin(encoder:GPUCommandEncoder, layer:number,timestampWrites?:GPURenderPassTimestampWrites) {
    const pass=encoder.beginRenderPass({label:"Landscape occluder layer "+layer,colorAttachments:[],timestampWrites,
      depthStencilAttachment:{view:views[layer],depthLoadOp:"clear",depthClearValue:1,depthStoreOp:"store"}});
    pass.setPipeline(terrainPipeline);pass.setBindGroup(0,groups[layer]);return pass;
  }
  const encoder=device.createCommandEncoder();
  const queries=timed?device.createQuerySet({type:"timestamp",count:12}):undefined;
  let qi=0;
  for(const layer of [0,1,2,4,5,6]){
    const pass=begin(encoder,layer,queries?{querySet:queries,beginningOfPassWriteIndex:qi,endOfPassWriteIndex:qi+1}:undefined);
    drawStatic(pass,false);pass.setPipeline(plantPipeline);drawStatic(pass,true);pass.end();qi+=2;
  }
  const result=queries?device.createBuffer({size:96,usage:GPUBufferUsage.QUERY_RESOLVE|GPUBufferUsage.COPY_SRC}):undefined;
  const read=result?device.createBuffer({size:96,usage:GPUBufferUsage.MAP_READ|GPUBufferUsage.COPY_DST}):undefined;
  if(queries && result && read){encoder.resolveQuerySet(queries,0,12,result,0);encoder.copyBufferToBuffer(result,0,read,0,96);}
  device.queue.submit([encoder.finish()]);
  let staticGpuMs: number|undefined;
  if(read){await read.mapAsync(GPUMapMode.READ);const t=new BigUint64Array(read.getMappedRange());staticGpuMs=Number(t[11]-t[0])/1e6;
    read.unmap();read.destroy();result!.destroy();queries!.destroy();}
  return {view:texture.createView({dimension:"2d-array"}),sampler:device.createSampler({compare:"less-equal",minFilter:"linear",magFilter:"linear"}),
    bytes:size*size*8*4+8*32,size,staticGpuMs,
    updateCore(encoder:GPUCommandEncoder,draw:(pass:GPURenderPassEncoder)=>void,query?:GPUQuerySet, direction?:number[]) {
      if(direction) {
        for(let i=0;i<4;i++) device.queue.writeBuffer(info[i],0,new Float32Array(direction));
        for(const layer of [0,1,2]) {
          const pass=begin(encoder,layer,query && !layer?{querySet:query,beginningOfPassWriteIndex:0}:undefined);
          drawStatic(pass,false);pass.setPipeline(plantPipeline);drawStatic(pass,true);pass.end();
        }
      }
      for(const layer of [3,7]){
        const stamps=query && !(direction && layer===3)?{querySet:query,...(layer===3?{beginningOfPassWriteIndex:0}:{endOfPassWriteIndex:1})}:undefined;
        const pass=begin(encoder,layer,stamps);draw(pass);
        pass.setPipeline(plantPipeline);drawStatic(pass,true,true);pass.end();
      }
    }};
}
