import type { View } from "./renderer";

interface ProbeGrove {
  templateId?: string;
  treeTemplate?:string;
  shape: GPUBuffer;
  vertices: number;
  source: Float32Array;
  visible: Float32Array;
  sourceSlots?: Uint32Array;
  count: number;
}

export const plantVisibilityShader = /* wgsl */ `
struct PlantIdVertex {
  @builtin(position) @invariant clip: vec4f,
  @location(0) @interpolate(flat) id: u32,
}
@vertex fn plantIdVertex(@location(0) local: vec4f, @location(1) origin: vec4f,
    @location(2) rotation: vec2f, @location(3) id: u32) -> PlantIdVertex {
  return PlantIdVertex(plantGeometry(local, origin, rotation).clip, id);
}
@fragment fn plantCoverage(@builtin(position) pixel: vec4f) -> @location(0) u32 {
  let point = textureLoad(positions, vec2i(pixel.xy), 0);
  let ground = select(0u, 0xfffffffeu, point.w != 0. && point.y >= seaLevel-.0001);
  return select(ground, 0xffffffffu, point.w == 3.);
}
@fragment fn plantIdFragment(@builtin(position) pixel: vec4f, @location(0) @interpolate(flat) id: u32) -> @location(0) u32 {
  if (textureLoad(positions, vec2i(pixel.xy), 0).w != 3.) { discard; }
  return id;
}
`;

// The original opaque pass writes with "less". An earlier coplanar plant wins a tie.
// Replay in reverse draw and instance order so the same ID wins the final color write.
export async function createPlantVisibilityProbe(device: GPUDevice, module: GPUShaderModule,
    plantBuffers: GPUVertexBufferLayout[], depthFormat: GPUTextureFormat) {
  const groupLayout = device.createBindGroupLayout({ entries: [
    { binding: 0, visibility: GPUShaderStage.VERTEX, buffer: { type: "uniform" } },
    { binding: 1, visibility: GPUShaderStage.FRAGMENT, texture: { sampleType: "unfilterable-float" } },
  ] });
  const layout = device.createPipelineLayout({ bindGroupLayouts: [groupLayout] });
  const targets: GPUColorTargetState[] = [{ format: "r32uint" }];
  const [coverage, ids] = await Promise.all([
    device.createRenderPipelineAsync({
      label: "Plant coverage from the opaque G-buffer", layout,
      vertex: { module, entryPoint: "fullScreen" },
      fragment: { module, entryPoint: "plantCoverage", targets },
      depthStencil: { format: depthFormat, depthWriteEnabled: false, depthCompare: "always" },
    }),
    device.createRenderPipelineAsync({
      label: "Visible plant instance IDs", layout,
      vertex: { module, entryPoint: "plantIdVertex", buffers: [...plantBuffers, {
        arrayStride: 4, stepMode: "instance", attributes: [{ shaderLocation: 3, offset: 0, format: "uint32" }],
      }] },
      fragment: { module, entryPoint: "plantIdFragment", targets },
      primitive: { cullMode: "back" },
      depthStencil: { format: depthFormat, depthWriteEnabled: false, depthCompare: "equal" },
    }),
  ]);

  function upload(label: string, data: Uint32Array<ArrayBuffer> | Float32Array<ArrayBuffer>) {
    const buffer = device.createBuffer({
      label, size: Math.max(4, data.byteLength), usage: GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST,
    });
    if (data.length) device.queue.writeBuffer(buffer, 0, data);
    return buffer;
  }

  return function encode(encoder: GPUCommandEncoder, width: number, height: number, frame: GPUBuffer,
      depth: GPUTextureView, positions: GPUTextureView, groves: readonly ProbeGrove[], view: View, exportLandMask = false) {
    const submittedInstances = groves.reduce((sum, grove) => sum + grove.count, 0);
    const totalInstances = groves.reduce((sum, grove) => sum + grove.source.length / 6, 0);
    const instanceIds = new Uint32Array(submittedInstances);
    const poses = new Float32Array(submittedInstances * 6);
    const distances = new Uint8Array(totalInstances + 1);
    const distantTrees = new Uint8Array(totalInstances + 1);
    const treeNames = [...new Set(groves.flatMap(grove => grove.treeTemplate ? [grove.treeTemplate] : []))];
    const treeIndex = new Uint8Array(totalInstances + 1);
    const templateNames = [...new Set(groves.flatMap(grove => grove.templateId ? [grove.templateId] : []))];
    const templateIndex = new Uint16Array(totalInstances + 1);
    let totalWithin150mXZ = 0;
    let base = 1, cursor = 0;
    const draws = groves.map(grove => {
      if (!grove.sourceSlots) throw new Error("Plant probe requires source instance indices");
      const first = cursor;
      const tree = grove.treeTemplate ? treeNames.indexOf(grove.treeTemplate)+1 : 0;
      const template = grove.templateId ? templateNames.indexOf(grove.templateId) + 1 : 0;
      for(let src=0;src<grove.source.length;src+=6){
        const dx=grove.source[src]-view.eye.x, dy=grove.source[src+1]-view.eye.y, dz=grove.source[src+2]-view.eye.z;
        const xz2=dx*dx+dz*dz, id=base+src/6;
        if(xz2<=150*150) totalWithin150mXZ++;
        distances[id]=Number(xz2<=150*150)+Number(xz2+dy*dy<=150*150);
        distantTrees[id] = Number(tree > 0 && xz2 >= 350 * 350);
        treeIndex[id]=tree;
        templateIndex[id]=template;
      }
      for (let slot = grove.count - 1; slot >= 0; slot--) {
        const src = slot * 6;
        const id = base + grove.sourceSlots[slot];
        instanceIds[cursor] = id;
        poses.set(grove.visible.subarray(src, src + 6), cursor++ * 6);

      }
      base += grove.source.length / 6;
      return { first, grove };
    });

    const sites = upload("Probe plant transforms", poses);
    const keys = upload("Probe plant IDs", instanceIds);
    const texture = device.createTexture({ size: [width, height], format: "r32uint",
      usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_SRC });
    const rowBytes = Math.ceil(width * 4 / 256) * 256;
    const buffer = device.createBuffer({ size: rowBytes * height, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ });
    const bind = device.createBindGroup({ layout: groupLayout, entries: [
      { binding: 0, resource: { buffer: frame } }, { binding: 1, resource: positions },
    ] });
    const pass = encoder.beginRenderPass({ label: "One-shot plant visibility",
      colorAttachments: [{ view: texture.createView(), loadOp: "clear", clearValue: [0,0,0,0], storeOp: "store" }],
      depthStencilAttachment: { view: depth, depthReadOnly: true },
    });
    pass.setBindGroup(0, bind);
    pass.setPipeline(coverage);
    pass.draw(3);
    pass.setPipeline(ids);
    for (const { first, grove } of draws.reverse()) {
      if (!grove.count) continue;
      pass.setVertexBuffer(0, grove.shape);
      pass.setVertexBuffer(1, sites, first * 24, grove.count * 24);
      pass.setVertexBuffer(2, keys, first * 4, grove.count * 4);
      pass.draw(grove.vertices, grove.count);
    }
    pass.end();
    encoder.copyTextureToBuffer({ texture }, { buffer, bytesPerRow: rowBytes }, [width, height]);
    const eye = view.eye.toArray(), forward = view.forward.toArray(), tangent = view.tangent;
    return async () => {
      try {
        await buffer.mapAsync(GPUMapMode.READ);
        const pixels = new Uint32Array(buffer.getMappedRange());
        const visible = new Set<number>();
        const landMask = exportLandMask ? new Uint8Array(width * height) : undefined;
        const foregroundFirstRow = Math.floor(height * 0.55);
        let plantPixels = 0, unmatchedPlantPixels = 0, foregroundPlantPixels = 0, foregroundGroundPixels = 0;
        for (let y = 0; y < height; y++) {
          const row = y * rowBytes / 4;
          for (let x = 0; x < width; x++) {
            const id = pixels[row + x];
            if (id === 0) continue;
            if (id === 0xfffffffe) {
              if (landMask) landMask[y * width + x] = 1;
              if (y >= foregroundFirstRow) foregroundGroundPixels++;
              continue;
            }
            plantPixels++;
            if (landMask) landMask[y * width + x] = 2;
            if (y >= foregroundFirstRow) foregroundPlantPixels++;
            if (id === 0xffffffff) unmatchedPlantPixels++;
            else if (id <= totalInstances) visible.add(id);
            else throw new Error(`Invalid plant ID ${id} at ${x},${y}`);
          }
        }
        let visibleWithin150mXZ = 0, visibleWithin150m3D = 0, visibleDistantTrees = 0;
        const visibleTrees:Record<string,number> = Object.fromEntries(treeNames.map(name=>[name,0]));
        const visibleTemplates: Record<string, number> = Object.fromEntries(templateNames.map(name => [name, 0]));
        for (const id of visible) {
          if(treeIndex[id]) visibleTrees[treeNames[treeIndex[id]-1]]++;
          if (templateIndex[id]) visibleTemplates[templateNames[templateIndex[id] - 1]]++;
          if (distances[id] >= 1) visibleWithin150mXZ++;
          if (distances[id] === 2) visibleWithin150m3D++;
          visibleDistantTrees += distantTrees[id];
        }
        return { width, height, eye, forward, tangent, totalInstances, submittedInstances, plantPixels,
          unmatchedPlantPixels, complete: unmatchedPlantPixels === 0, visibleInstances: visible.size,
          visibleWithin150mXZ, visibleWithin150m3D, totalWithin150mXZ, visibleTrees, visibleTemplates, visibleDistantTrees,
          foregroundPlantPixels, foregroundGroundPixels, landMask };
      } finally {
        buffer.destroy();
        texture.destroy();
        keys.destroy();
        sites.destroy();
      }
    };
  };
}

export interface PlantVisibilityResult {
  width: number;
  height: number;
  eye: number[];
  forward: number[];
  tangent: number;
  totalInstances: number;
  submittedInstances: number;
  plantPixels: number;
  unmatchedPlantPixels: number;
  complete: boolean;
  visibleInstances: number;
  visibleWithin150mXZ: number;
  visibleWithin150m3D: number;
  totalWithin150mXZ: number;
  visibleTrees: Record<string,number>;
  visibleDistantTrees: number;
  visibleTemplates: Record<string, number>;
  foregroundPlantPixels: number;
  foregroundGroundPixels: number;
  landMask?: Uint8Array;
}
