import type { blockTerrainAtlas } from "./terrains/terrainProfile";
import { blockSize, type Cell, type Changes } from "./protocol";

type MaterialAtlas = NonNullable<ReturnType<typeof blockTerrainAtlas>>;
const atlasBinding = 16;

export function createTerrainMaterialGpu(device: GPUDevice, atlas: MaterialAtlas, frame: GPUBuffer) {
  const buffer = device.createBuffer({ label: "Terrain material columns and runs",
    size: atlas.offsets.byteLength + atlas.runs.byteLength, usage: GPUBufferUsage.STORAGE, mappedAtCreation: true });
  const data = new Uint32Array(buffer.getMappedRange());
  data.set(atlas.offsets);
  data.set(atlas.runs, atlas.offsets.length);
  buffer.unmap();
  const entry = { binding: atlasBinding, resource: { buffer } };
  const layoutEntry: GPUBindGroupLayoutEntry = { binding: atlasBinding, visibility: GPUShaderStage.FRAGMENT, buffer: { type: "read-only-storage" } };
  // X/Z form each image, Y selects the layer. The portable 2D array limit covers all 128 layers.
  const updated = device.createTexture({ label: "Changed core materials", size: [512, 512, 128], format: "r8uint",
    usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST });
  const updateLayout: GPUBindGroupLayoutEntry = { binding: 17, visibility: GPUShaderStage.FRAGMENT,
    texture: { sampleType: "uint", viewDimension: "2d-array" } };
  const frameLayout = device.createBindGroupLayout({ entries: [
    { binding: 0, visibility: GPUShaderStage.VERTEX, buffer: { type: "uniform" } },
  ] });
  const bodyLayout = device.createBindGroupLayout({ entries: [
    { binding: 0, visibility: GPUShaderStage.VERTEX, buffer: { type: "uniform" } },
    { binding: 1, visibility: GPUShaderStage.FRAGMENT, buffer: { type: "uniform" } },
    { binding: 2, visibility: GPUShaderStage.FRAGMENT, buffer: { type: "read-only-storage" } },
  ] });
  const bodyFrame = device.createBindGroup({ layout: frameLayout, entries: [{ binding: 0, resource: { buffer: frame } }] });
  const tile = new Uint8Array(blockSize ** 3);
  return { bytes: buffer.size + 512 * 512 * 128, entries: [entry, { binding: 17, resource: updated.createView() }],
    layoutEntries: [layoutEntry, updateLayout], bodyFrame,
    update({ materialBlockKeys: keys, materialBlockOffsets: offsets, materialBlockValues: values }: Changes) {
      if (!keys || !offsets || !values) return;
      for (let b = 0; b < keys.length / 3; b++) {
        const [start, end] = [offsets[b], offsets[b + 1]];
        if (end - start === 1) tile.fill(values[start] + 1);
        else {
          if (end - start !== tile.length) throw new Error("Invalid material change block");
          for (let y = 0; y < blockSize; y++) for (let z = 0; z < blockSize; z++) for (let x = 0; x < blockSize; x++) {
            tile[x + blockSize * (z + blockSize * y)] = 1 + values[start + x + blockSize * (y + blockSize * z)];
          }
        }
        const [bx, by, bz] = keys.subarray(b * 3, b * 3 + 3);
        device.queue.writeTexture({ texture: updated, origin: [bx * blockSize, bz * blockSize, by * blockSize] },
          tile, { bytesPerRow: blockSize, rowsPerImage: blockSize }, [blockSize, blockSize, blockSize]);
      }
    },
    bodyPipelineLayout: device.createPipelineLayout({ bindGroupLayouts: [frameLayout, bodyLayout] }),
    bindBody(object: GPUBuffer, cells: Int32Array, ids: Uint8Array, minimum: Cell, size: Cell) {
      if (ids.length !== cells.length / 3) throw new Error("Missing body cell materials");
      const length = size[0] * size[1] * size[2];
      const materials = device.createBuffer({ label: "Body cell materials", size: Math.ceil(length / 4) * 4,
        usage: GPUBufferUsage.STORAGE, mappedAtCreation: true });
      const bytes = new Uint8Array(materials.getMappedRange());
      for (let i = 0; i < ids.length; i++) {
        const x = cells[3*i] - minimum[0], y = cells[3*i+1] - minimum[1], z = cells[3*i+2] - minimum[2];
        bytes[x + size[0] * (y + size[1] * z)] = ids[i];
      }
      materials.unmap();
      device.queue.writeBuffer(object, 32, new Int32Array([...minimum, 0, ...size, 0]));
      const group = device.createBindGroup({ layout: bodyLayout, entries: [
        { binding: 0, resource: { buffer: object } }, { binding: 1, resource: { buffer: object } },
        { binding: 2, resource: { buffer: materials } },
      ] });
      return { group, materials };
    } };
}

export function terrainMaterialShader(atlas: MaterialAtlas) {
  return /* wgsl */ `
@group(0) @binding(${atlasBinding}) var<storage, read> materialColumns: array<u32>;
@group(0) @binding(17) var changedTerrainMaterials: texture_2d_array<u32>;
fn atlasMaterial(worldCell: vec3i, exteriorTop: bool) -> u32 {
  let cell = worldCell - vec3i(${atlas.originCells.join(",")});
  if (any(cell < vec3i(0)) || any(cell >= vec3i(${atlas.width},${atlas.height},${atlas.depth}))) { return 0u; }
  let column = u32(cell.x + cell.z * ${atlas.width});
  let end = materialColumns[column + 1u];
  var sample = 0u;
  var highest = 0u;
  var airAboveSolid = false;
  var hasOverhang = false;
  var lower = 0u;
  for (var i = materialColumns[column]; i < end; i++) {
    let run = materialColumns[${atlas.offsets.length}u + i];
    let id = run & 255u;
    if (u32(cell.y) >= lower && u32(cell.y) < (run >> 8u)) {
      if (!exteriorTop) { return id; }
      sample = id;
    }
    lower = run >> 8u;
    if (id == 0u && highest != 0u) { airAboveSolid = true; }
    if (id != 0u && id != 255u) {
      hasOverhang = hasOverhang || airAboveSolid;
      highest = id;
    }
  }
  // LOD top faces represent the terrain surface even where their drawn height is coarser.
  // Disconnected intervals are rasterized at native pitch and retain their own materials.
  return select(sample,highest,exteriorTop && !hasOverhang && highest != 0u);
}
struct MaterialBody { pose: vec4f, rotation: vec4f, minimum: vec4i, size: vec4i }
@group(1) @binding(1) var<uniform> materialBody: MaterialBody;
@group(1) @binding(2) var<storage,read> bodyMaterialBytes: array<u32>;
fn bodyMaterial(point: vec3f, normal: vec3f) -> u32 {
  let inverse = vec4f(-materialBody.rotation.xyz, materialBody.rotation.w);
  let local = rotate(point - materialBody.pose.xyz - normal * .002, inverse);
  let cell = clamp(vec3i(floor(local / pitch)) - materialBody.minimum.xyz, vec3i(0), materialBody.size.xyz - vec3i(1));
  let i = u32(cell.x + materialBody.size.x * (cell.y + materialBody.size.y * cell.z));
  return (bodyMaterialBytes[i >> 2u] >> (8u * (i & 3u))) & 255u;
}
@fragment fn materialBodyFragment(vertex: Vertex) -> Surface {
  let id = bodyMaterial(vertex.point, vertex.normal);
  let n = quantizeToF16(vertex.normal);
  // Negative owner tags keep the dynamic surface layer and preserve its material after rotation.
  return Surface(vec4f(vertex.point, 1.), vec4f(n, -1. - f32(id)), dot(n, vertex.point));
}
fn visibleMaterial(point: vec3f, normal: vec3f, owner: f32) -> u32 {
  if (owner < 0.) { return u32(-owner - 1.); }
  // Generated exterior faces share the far layer (2) with the source atlas.
  if (owner>2. && owner<3.) { return u32(round(fract(owner)*256.)); }
  let cell = vec3i(floor((point - normal * .002) / pitch));
  if (owner == 0. && all(cell >= vec3i(0)) && all(cell < vec3i(512,128,512))) {
    let changed = textureLoad(changedTerrainMaterials,cell.xz,cell.y,0).r;
    if (changed != 0u) { return changed - 1u; }
  }
  return atlasMaterial(cell, owner == 2. && normal.y == 1.);
}
`;
}
