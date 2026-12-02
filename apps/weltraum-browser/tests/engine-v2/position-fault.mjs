export function readRgba16Float(view, offset) {
  return Array.from({length:4},(_,channel)=>view.getFloat16(offset+channel*2,true));
}

// Browser-only diagnostic. Writes just one pair of raw position texels per injection.
export function installPositionFaults(bypass) {
  const normalViews=new WeakMap(),passInfo=new WeakMap(),bindings=new WeakMap();
  let device,raw,normal,depth,plane,canonical,source,enabled=false,point,collector,repairShaders=0,writes=0,requested=[],composed;
  const configure=GPUCanvasContext.prototype.configure;
  GPUCanvasContext.prototype.configure=function(desc){device=desc.device;return configure.call(this,desc);};
  const texture=GPUDevice.prototype.createTexture;
  GPUDevice.prototype.createTexture=function(desc){
    if(desc.format==="rgba32float")desc={...desc,usage:desc.usage|GPUTextureUsage.COPY_DST|GPUTextureUsage.COPY_SRC};
    if(desc.label==="Scene linear RGB")desc={...desc,usage:desc.usage|GPUTextureUsage.COPY_SRC};
    return texture.call(this,desc);
  };
  const createView=GPUTexture.prototype.createView;
  GPUTexture.prototype.createView=function(...args){
    const view=createView.apply(this,args);normalViews.set(view,this);return view;
  };
  const shader=GPUDevice.prototype.createShaderModule;
  GPUDevice.prototype.createShaderModule=function(desc){
    if(desc.label==="Resolve surface positions"){
      repairShaders++;
      if(bypass){
        const pattern=/if\s*\(\s*repair\s*\)\s*\{/;
        if(!pattern.test(desc.code))throw Error("Passthrough findet den äußeren Rekonstruktionszweig nicht");
        desc={...desc,code:desc.code.replace(pattern,"if (false) {")};
      }
    }
    return shader.call(this,desc);
  };
  const begin=GPUCommandEncoder.prototype.beginRenderPass;
  GPUCommandEncoder.prototype.beginRenderPass=function(desc){
    const plant=desc.label==="Lagoon plants";
    if(plant)desc={...desc,depthStencilAttachment:{...desc.depthStencilAttachment,depthStoreOp:"store"}};
    if(desc.label==="Lagoon water"&&requested.length){
      const target=normalViews.get(desc.colorAttachments[0].view);
      if(target?.format!=="rgba16float")throw Error("Pre-Water erwartet rgba16float, erhalten: "+target?.format);
      composed=device.createBuffer({size:requested.length*256,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ});
      for(let i=0;i<requested.length;i++){
        this.copyTextureToBuffer({texture:target,origin:requested[i]},{buffer:composed,offset:i*256},[1,1]);
      }
    }
    const pass=begin.call(this,desc);
    if(plant){
      raw=normalViews.get(desc.colorAttachments[0].view);
      normal=normalViews.get(desc.colorAttachments[1].view);
      plane=normalViews.get(desc.colorAttachments[2]?.view);
      depth=normalViews.get(desc.depthStencilAttachment.view);
      passInfo.set(pass,this);
    }
    return pass;
  };
  const end=GPURenderPassEncoder.prototype.end;
  GPURenderPassEncoder.prototype.end=function(){
    const result=end.call(this),encoder=passInfo.get(this);
    if(encoder && enabled){
      source??=device.createBuffer({size:32,usage:GPUBufferUsage.COPY_SRC|GPUBufferUsage.COPY_DST});
      const value=point.value??[0,0,0,0];
      device.queue.writeBuffer(source,0,new Float32Array([...value,...value]));
      const rects=point.rects??(Array.isArray(point[0])?point:[[point[0],point[1],2]]);
      for(const [x,y,width] of rects)encoder.copyBufferToTexture({buffer:source},{texture:raw,origin:[x,y]},[width,1]);
      writes++;
    }
    return result;
  };
  const bind=GPUDevice.prototype.createBindGroup;
  GPUDevice.prototype.createBindGroup=function(desc){
    const group=bind.call(this,desc);
    const entries=Object.fromEntries(desc.entries.map(e=>[e.binding,normalViews.get(e.resource)]));
    if(entries[1]?.format==="rgba32float" && entries[2]?.format==="rgba16float" && entries[8]?.width===1)bindings.set(group,entries[1]);
    return group;
  };
  const set=GPURenderPassEncoder.prototype.setBindGroup;
  GPURenderPassEncoder.prototype.setBindGroup=function(index,group,...rest){
    if(bindings.has(group))canonical=bindings.get(group);
    return set.call(this,index,group,...rest);
  };

  // The actual depth24plus texture is sampled on the GPU. Each value is paired
  // with the exact source position, canonical position and receiver normal.
  async function sample(points,output,submit) {
    if(!collector){
      collector=device.createComputePipeline({layout:"auto",compute:{entryPoint:"main",module:device.createShaderModule({code:`
        @group(0) @binding(0) var raw:texture_2d<f32>; @group(0) @binding(1) var canon:texture_2d<f32>;
        @group(0) @binding(2) var norm:texture_2d<f32>; @group(0) @binding(3) var z:texture_depth_2d;
        @group(0) @binding(4) var<storage,read> coords:array<vec2u>;
        @group(0) @binding(5) var<storage,read_write> data:array<vec4f>;
        ${plane?"@group(0) @binding(6) var surfaces:texture_2d<f32>;":""}
        @compute @workgroup_size(1) fn main(@builtin(global_invocation_id) id:vec3u){
          let i=id.x; let p=vec2i(coords[i]);
          data[i*4]=textureLoad(raw,p,0);data[i*4+1]=textureLoad(canon,p,0);
          data[i*4+2]=textureLoad(norm,p,0);data[i*4+3]=vec4f(textureLoad(z,p,0),${plane?"textureLoad(surfaces,p,0).x":"0."},0.,0.);
        }`})}});
    }
    const size=points.length*64;
    const coords=device.createBuffer({size:points.length*8,usage:GPUBufferUsage.STORAGE|GPUBufferUsage.COPY_DST});
    device.queue.writeBuffer(coords,0,new Uint32Array(points.flat()));
    const packed=device.createBuffer({size,usage:GPUBufferUsage.STORAGE|GPUBufferUsage.COPY_SRC});
    const copy=device.createBuffer({size,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ});
    const colors=device.createBuffer({size:points.length*256,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ});
    const encoder=device.createCommandEncoder();
    const pass=encoder.beginComputePass();pass.setPipeline(collector);
    const resources=[raw.createView(),canonical.createView(),normal.createView(),depth.createView(),{buffer:coords},{buffer:packed}];
    if(plane)resources.push(plane.createView());
    pass.setBindGroup(0,device.createBindGroup({layout:collector.getBindGroupLayout(0),entries:resources.map((resource,binding)=>({binding,resource}))}));
    pass.dispatchWorkgroups(points.length);pass.end();encoder.copyBufferToBuffer(packed,0,copy,0,size);
    for(let i=0;i<points.length;i++){
      encoder.copyTextureToBuffer({texture:output,origin:points[i]},{buffer:colors,offset:i*256},[1,1]);
    }
    device.queue.submit([encoder.finish()]);
    await Promise.all([submit,copy.mapAsync(GPUMapMode.READ),colors.mapAsync(GPUMapMode.READ),composed.mapAsync(GPUMapMode.READ)]);
    const floats=new Float32Array(copy.getMappedRange()),bytes=new Uint8Array(colors.getMappedRange()),pre=new DataView(composed.getMappedRange());
    const data=points.map(([x,y],i)=>{
      const start=i*16,k=i*256,color=Array.from(bytes.subarray(k,k+4));
      if(output.format==="bgra8unorm")[color[0],color[2]]=[color[2],color[0]];
      return {x,y,raw:Array.from(floats.subarray(start,start+4)),canonical:Array.from(floats.subarray(start+4,start+8)),
        normal:Array.from(floats.subarray(start+8,start+12)),depth:floats[start+12],plane:plane?floats[start+13]:null,
        preWaterLinearRgba:readRgba16Float(pre,k),color};
    });
    copy.unmap();colors.unmap();composed.unmap();for(const b of [coords,packed,copy,colors,composed])b.destroy();
    return {repairShaders,writes,data};
  }
  return {prepare(p,points){point=p;enabled=Boolean(p);requested=points??[];},sample};
}
