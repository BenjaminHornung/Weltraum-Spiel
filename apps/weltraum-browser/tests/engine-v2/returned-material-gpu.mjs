// Run from the application's Vite page. This reads four bytes from the real material lookup.
import { createTerrainMaterialGpu, terrainMaterialShader } from "/src/engine-v2/terrainMaterialGpu.ts";
import { sprengplatzShader } from "/src/engine-v2/shaders.ts";
import { landscapeShader } from "/src/engine-v2/lagoonShaders.ts";
import { siteAppearance } from "/src/engine-v2/biomeAppearance.ts";
import { terrainSite } from "/src/engine-v2/terrains/sites.ts";
import { siteProfile } from "/src/engine-v2/terrains/siteProfile.ts";
import { blockTerrainAtlas, loadTerrainProfileAssets } from "/src/engine-v2/terrains/terrainProfile.ts";

export async function returnedMaterialProbe() {
  const site = terrainSite("wueste"), profile = siteProfile(site);
  await loadTerrainProfileAssets(profile);
  const device = await (await navigator.gpu.requestAdapter({ powerPreference:"high-performance" })).requestDevice();
  const worker = new Worker("/src/engine-v2/simulation.worker.ts", { type:"module" });
  try {
    const atlas = blockTerrainAtlas(profile);
    const uniform = device.createBuffer({ size:128, usage:GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST });
    const gpu = createTerrainMaterialGpu(device, atlas, uniform);
    const code = sprengplatzShader + terrainMaterialShader(atlas) + landscapeShader(siteAppearance(site), false) + `
fn materialPixel(id:u32) -> vec4u {
  let ground = blockSurface(id);
  return vec4u(vec3u(round(ground.albedo * 255.)), ground.kind);
}
@fragment fn returnProbe() -> @location(0) vec4u {
  return materialPixel(visibleMaterial(vec3f(359.5,97.,249.5)*pitch, vec3f(0,1,0), 0.));
}
@fragment fn exteriorProbe() -> @location(0) vec4u {
  return materialPixel(visibleMaterial(vec3f(-52.8125,7.875,3.0625), vec3f(0,1,0), 2.));
}
@fragment fn bodyProbe() -> @location(0) vec4u {
  let id = bodyMaterial(vec3f(3.8125,2.125,2.9375),vec3f(0,1,0));
  return materialPixel(id);
}`;
    const module = device.createShaderModule({ code });
    const errors = (await module.getCompilationInfo()).messages.filter(m=>m.type==="error");
    if (errors.length) throw Error(errors.map(e=>e.message).join("\n"));
    const layout = device.createBindGroupLayout({ entries:gpu.layoutEntries });
    const group = device.createBindGroup({ layout, entries:gpu.entries });
    const stationary = device.createPipelineLayout({ bindGroupLayouts:[layout] });
    const pipeline = (entryPoint, layout) => device.createRenderPipelineAsync({
      layout, vertex:{module,entryPoint:"fullScreen"}, fragment:{module,entryPoint,targets:[{format:"rgba8uint"}]},
    });
    const [ground, exterior, body] = await Promise.all([pipeline("returnProbe", stationary),pipeline("exteriorProbe",stationary),
      pipeline("bodyProbe",gpu.bodyPipelineLayout)]);
    const target = device.createTexture({ size:[1,1], format:"rgba8uint",usage:GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_SRC });
    const output = device.createBuffer({ size:4,usage:GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST });
    async function read(pipeline, groups) {
      const enc = device.createCommandEncoder();
      const pass = enc.beginRenderPass({colorAttachments:[{view:target.createView(),loadOp:"clear",storeOp:"store",clearValue:[0,0,0,0]}]});
      pass.setPipeline(pipeline);
      groups.forEach((g,i)=>pass.setBindGroup(i,g));
      pass.draw(3); pass.end();
      enc.copyTextureToBuffer({texture:target},{buffer:output},[1,1]);
      device.queue.submit([enc.finish()]);
      await output.mapAsync(GPUMapMode.READ);
      const pixel = [...new Uint8Array(output.getMappedRange())];
      output.unmap();
      return pixel;
    }
    const before = await read(ground,[group]), exteriorRock = await read(exterior,[group]);
    await new Promise((resolve,reject)=>{
      const timer = setTimeout(()=>reject(Error("Timed out waiting for delivered desert step 72")),90000);
      worker.onerror = event=>{ clearTimeout(timer); reject(Error(event.message)); };
      worker.onmessage = ({ data })=>{
        if (data.type==="error") {clearTimeout(timer);reject(Error(data.message));return;}
        gpu.update(data.changes);
        if(data.type==="step" && data.report.step===72){ clearTimeout(timer);resolve();return; }
        worker.postMessage({type:"advance-step"});
      };
      worker.postMessage({type:"start",terrain:"wueste",seed:2101,haufenCount:200,measure:true,manualSteps:true,
        wasmUrl:location.origin+"/engine-v2/simd/hestia_core.js"});
    });
    const returnedSand = await read(ground,[group]);
    const object = device.createBuffer({size:64,usage:GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST});
    device.queue.writeBuffer(object,0,new Float32Array([4,2,3,1,0,1,0,0]));
    const cells = new Int32Array([0,0,0,1,0,0]);
    async function released(materials) {
      const state = gpu.bindBody(object,cells,new Uint8Array(materials),[0,0,0],[2,1,1]);
      const pixel = await read(body,[gpu.bodyFrame,state.group]);
      state.materials.destroy();
      return pixel;
    }
    const firstBody = await released([1,returnedSand[3]]), secondBody = await released([3,1]);
    // Same previously-empty voxel with a rock material replacement must change its actual RGB.
    gpu.update({materialBlockKeys:new Int32Array([22,6,15]),materialBlockOffsets:new Uint32Array([0,1]),materialBlockValues:new Uint8Array([1])});
    const replacedRock = await read(ground,[group]);
    const result = {before,returnedSand,exteriorRock,firstBody,secondBody,replacedRock};
    // Reference bytes are round(255 * ((sRGB / 255 + .055) / 1.055)^2.4).
    // Sand uses sRGB (220,188,121) and rock uses (170,139,92) from the source palette.
    const sand = [183,128,49,3], rock = [103,66,27,1];
    const expected = [[...sand.slice(0,3),0],sand,rock,sand,rock,rock];
    if (JSON.stringify(Object.values(result)) !== JSON.stringify(expected)) throw Error(JSON.stringify({expected,result}));
    return result;
  } finally {worker.terminate();device.destroy();}
}
