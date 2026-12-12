import { Box3, Vector3 } from "three";
import { createCityDraw } from "./stadtblock/cityDraw";
import { cityColorWGSL } from "./stadtblock/cityMaterialShader";
import type { CityScene } from "./stadtblock/cityDraw";
import { blockSize, cellMeters, clockMs, type Cell, type Changes, type Poses } from "./protocol";
import { bodyMesh, type TerrainProjection } from "./terrain";
import { createMeshShader, sprengplatzShader, surfacePositionResolveShader } from "./shaders";
import { createVoxelLighting, updateCasterPose, type VoxelBody } from "./voxelLighting";
import { createGpuLoad } from "./gpuLoad";
import { displayShader, exposureEV } from "./displayTransform";
import { createParticles } from "./particles";
import { createLandscapeScene, plantBuffers } from "./lagoonScene";
import { landscapeShader } from "./lagoonShaders";
import type { WaterView } from "./umwelt/waterView";
import { airShader,type AirView } from "./umwelt/airView";
import type { WeatherView } from "./umwelt/weatherView";
import type { RainView } from "./umwelt/rainView";
import { terrainSite, type TerrainSiteId } from "./terrains/sites";
import { createLandscapeShadows } from "./landscapeShadows";
import { createPlantLayer } from "./plantLayer";
import { createPlantVisibilityProbe, plantVisibilityShader, type PlantVisibilityResult } from "./plantVisibilityProbe";
import { blockMaterialProbeShader, createGroundMaterialProbe, groundMaterialProbeShader, type GroundMaterialSample } from "./groundMaterialProbe";
import { createTerrainMaterialGpu, terrainMaterialShader } from "./terrainMaterialGpu";
import { lagoonQualityProfiles, type LagoonQuality } from "./lagoonQuality";

interface Mesh {
  buffer: GPUBuffer;
  quads: number;
}

interface Body extends VoxelBody {
  materials?: GPUBuffer;
  mesh: Mesh;
  object: GPUBuffer;
  group: GPUBindGroup;
}

export interface View {
  eye: Vector3;
  right: Vector3;
  up: Vector3;
  forward: Vector3;
  tangent: number;
}

export interface GpuTimes { frameMs: number; rasterMs: number; resolveMs: number; halfLightMs: number; composeMs: number; displayMs: number; loadMs?: number; plantsMs?: number; waterMs?: number; shadowUpdateMs?: number }

const vertexBuffers: GPUVertexBufferLayout[] = [{
  arrayStride: 24, stepMode: "instance",
  attributes: [{ shaderLocation: 0, offset: 0, format: "float32x4" },
    { shaderLocation: 1, offset: 16, format: "float32x2" }],
}];
const posFormat = "rgba32float";
const normalFormat = "rgba16float";
const planeFormat = "r32float";
const depthFormat = "depth24plus";
const radianceFormat = "rgba16float";
const sun = new Vector3(-0.62, 0.61, 0.49).normalize();
const blockMeters = blockSize * cellMeters;

function textureTarget(device: GPUDevice, size: GPUExtent3D, format: GPUTextureFormat, copySource = false,
  outputUsage = GPUTextureUsage.RENDER_ATTACHMENT, label?: string) {
  const texture = device.createTexture({
    label, size, format, usage: outputUsage | GPUTextureUsage.TEXTURE_BINDING | (copySource ? GPUTextureUsage.COPY_SRC : 0),
  });
  return { texture, view: texture.createView() };
}

function createBuffers(device: GPUDevice, width: number, height: number, samplePositions: boolean, lightFormat: GPUTextureFormat, lightStride:number) {
  const fullSize = [width, height];
  const halfSize = [Math.ceil(width / lightStride), Math.ceil(height / lightStride)];
  const rawPosition = textureTarget(device, fullSize, posFormat, samplePositions, GPUTextureUsage.RENDER_ATTACHMENT, "Raw surface positions");
  const plane = textureTarget(device, fullSize, planeFormat, samplePositions, GPUTextureUsage.RENDER_ATTACHMENT, "Surface planes");
  const radiance = textureTarget(device, fullSize, radianceFormat, false, GPUTextureUsage.RENDER_ATTACHMENT, "Scene linear RGB");
  const sets = [0, 1].map(() => ({
    position: textureTarget(device, fullSize, posFormat, samplePositions, GPUTextureUsage.STORAGE_BINDING, "Resolved surface positions"),
    normal: textureTarget(device, fullSize, normalFormat),
    depth: textureTarget(device, fullSize, depthFormat),
    light: textureTarget(device, halfSize, lightFormat),
  }));
  return {
    sets, rawPosition, plane, radiance,
    destroy() {
      radiance.texture.destroy();
      rawPosition.texture.destroy();
      plane.texture.destroy();
      for (const { position, normal, depth, light } of sets) {
        position.texture.destroy();
        normal.texture.destroy();
        depth.texture.destroy();
        light.texture.destroy();
      }
    },
  };
}

export type LightProfile = "no-bodies" | "no-terrain" | "no-dirty-history" | "no-rays-or-dirty-history";

export async function createRenderer(canvas: HTMLCanvasElement, measure: boolean, fail: (message: string) => void,
  powerPreference?: GPUPowerPreference, cacheScene = false,
  diagnostic?: { lightProfile?: LightProfile; gpuLoad?: number; queueLimit?: 1 | 2; quality?: LagoonQuality; probeQuality?: boolean; colorChart?: boolean; referenceCurve?: boolean; effects?: URLSearchParams },
  landscapeSeed?: number, siteId: TerrainSiteId = "lagune", city?: CityScene, cityColors = Boolean(city)) {
  const { lightProfile, gpuLoad, queueLimit = 2 } = diagnostic ?? {};
  const adapter = await navigator.gpu?.requestAdapter(powerPreference ? { powerPreference } : undefined);
  if (!adapter) throw new Error("WebGPU-Adapter fehlt.");
  const timed = Boolean(measure || diagnostic?.probeQuality) && adapter.features.has("timestamp-query");
  const device = await adapter.requestDevice({ requiredFeatures: timed ? ["timestamp-query"] : [] });
  const { vendor, device: deviceId, architecture, description, isFallbackAdapter } = adapter.info;
  const adapterInfo = { vendor, device: deviceId, architecture, description, isFallbackAdapter, timestampQuery: timed };
  const context = canvas.getContext("webgpu");
  if (!context) throw new Error("WebGPU-Canvas fehlt.");
  const format = navigator.gpu.getPreferredCanvasFormat();
  const displayFormat: GPUTextureFormat = format === "bgra8unorm" ? "bgra8unorm-srgb" : "rgba8unorm-srgb";
  context.configure({ device, format, viewFormats: [displayFormat], colorSpace: "srgb", alphaMode: "opaque",
    ...(cacheScene ? { usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_DST } : {}) });
  device.addEventListener("uncapturederror", event => fail(event.error.message));
  void device.lost.then(info => { if (info.reason !== "destroyed") fail(info.message); });

  const reference = Boolean(diagnostic?.referenceCurve || diagnostic?.colorChart);
  const output = device.createShaderModule({ label: "Display transform", code: displayShader });
  const display = await device.createRenderPipelineAsync({
    label: "Exposure and tone curve to sRGB", layout: "auto",
    vertex: { module: output, entryPoint: "fullScreen" },
    fragment: { module: output, entryPoint: "display", constants: {
      exposureEV: reference ? exposureEV : .25, reference: Number(reference),
    }, targets: [{ format: displayFormat }] },
  });
  const chart = diagnostic?.colorChart && await device.createRenderPipelineAsync({
    label: "26 linear calibration patches", layout: "auto",
    vertex: { module: output, entryPoint: "fullScreen" },
    fragment: { module: output, entryPoint: "chart", targets: [{ format: radianceFormat }] },
  });
  const particles = createParticles(device);

  const quality = diagnostic?.quality ?? 2;
  const profile = lagoonQualityProfiles[quality];
  const reduced = quality === 1;
  const site = terrainSite(siteId);
  const lagoon = landscapeSeed === undefined ? undefined : await createLandscapeScene(device, site, landscapeSeed, measure, reduced);
  let waterView: WaterView | undefined;
  const waterSize = site.water ? 512 : 1;
  const waterTexture = lagoon && device.createTexture({ label: "Water occupancy", size: [waterSize, waterSize],
    format: "rgba32uint", usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST });
  const sunDirection = lagoon ? new Vector3(...lagoon.appearance.sun).normalize() : sun;
  const shadows = lagoon ? await createLandscapeShadows(device, profile.shadowResolution, lagoon.appearance.sun,
    vertexBuffers, plantBuffers, timed, lagoon.drawStaticOccluders) : undefined;
  let coreShadowDirty = true;
  const lightFormat = "r32uint";
  const lightStride = lagoon ? profile.lightStride : 2;
  const frameData = new Float32Array(28);
  const uniform = (size: number) => device.createBuffer({ size, usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST });
  const frame = uniform(frameData.byteLength);
  let airView:AirView|undefined;
  let airRevision=-1;
  const airTexture=device.createTexture({label:"Outdoor air, smoke, dust and gas",dimension:"3d",
    size:lagoon||cityColors?[128,32,128]:[1,1,1],format:"rgba8unorm",usage:GPUTextureUsage.COPY_DST|GPUTextureUsage.TEXTURE_BINDING});
  let weather:WeatherView|undefined;
  let lastMinute=-1,cloudRevision=-1;
  const skyState=lagoon && uniform(96);
  let rainView:RainView|undefined;
  let rainRevision=-1,plantRevision=0;
  const films=lagoon && device.createTexture({label:"Wet surfaces",size:[512,512],format:"rgba32uint",
    usage:GPUTextureUsage.COPY_DST|GPUTextureUsage.TEXTURE_BINDING});
  const cloudMap=lagoon && device.createTexture({label:"Weather columns",size:[64,64],format:"rgba8unorm",
    usage:GPUTextureUsage.COPY_DST|GPUTextureUsage.TEXTURE_BINDING});
  const atlas = lagoon?.appearance.groundSurface === "materials" ? lagoon.materialAtlas : undefined;
  if (lagoon?.appearance.groundSurface === "materials" && !atlas) throw Error("Missing terrain material atlas");
  const materialGpu = atlas && createTerrainMaterialGpu(device, atlas, frame);
  const voxelLighting = createVoxelLighting(device);
  const uniformLayout = device.createBindGroupLayout({
    entries: [{ binding: 0, visibility: GPUShaderStage.VERTEX, buffer: { type: "uniform" } }],
  });
  const bindUniform = (buffer: GPUBuffer) => device.createBindGroup({
    layout: uniformLayout, entries: [{ binding: 0, resource: { buffer } }],
  });
  const cityGeometry = city && createCityDraw(device, bindUniform, city);
  if (city) for (const block of city.city.lightBlocks) voxelLighting.updateBlock(block);
  const frameGroup = bindUniform(frame);
  const stationaryObject = uniform(32);
  device.queue.writeBuffer(stationaryObject, 0, new Float32Array([0, 0, 0, 0, 0, 0, 0, 1]));
  const stationaryGroup = bindUniform(stationaryObject);
  const farObject = lagoon ? uniform(32) : undefined;
  if (farObject) device.queue.writeBuffer(farObject, 0, new Float32Array([0,0,0,2,0,0,0,1]));
  const farGroup = farObject ? bindUniform(farObject) : undefined;
  const meshLayout = device.createPipelineLayout({ bindGroupLayouts: [uniformLayout, uniformLayout] });
  const resolveLayout = device.createBindGroupLayout({
    entries: [
      { binding: 0, visibility: GPUShaderStage.COMPUTE, buffer: {} },
      ...[1, 2, 4, 5, 8].map(binding =>
        ({ binding, visibility: GPUShaderStage.COMPUTE, texture: { sampleType: "unfilterable-float" as const } })),
      ...[3, 6].map(binding => ({ binding, visibility: GPUShaderStage.COMPUTE, texture: { sampleType: "depth" as const } })),
      { binding: 7, visibility: GPUShaderStage.COMPUTE, storageTexture: { format: posFormat, access: "write-only" } },
    ],
  });
  const resolvePipeline = await device.createComputePipelineAsync({
    label: "Resolve surface positions", layout: device.createPipelineLayout({ bindGroupLayouts: [resolveLayout] }),
    compute: { module: device.createShaderModule({ label: "Resolve surface positions", code: surfacePositionResolveShader }),
      entryPoint: "resolvePositions", constants: { lagoonMode: Number(Boolean(lagoon)) } },
  });
  const lightingLayout = device.createBindGroupLayout({
    entries: [
      { binding: 0, visibility: GPUShaderStage.FRAGMENT, buffer: {} },
      ...[1, 2, 8, 9].map(binding =>
        ({ binding, visibility: GPUShaderStage.FRAGMENT, texture: { sampleType: "unfilterable-float" as const } })),
      ...(lagoon ? [
        { binding:11, visibility:GPUShaderStage.FRAGMENT, texture:{sampleType:"float" as const} },
        { binding:12, visibility:GPUShaderStage.FRAGMENT, sampler:{type:"filtering" as const} },
        { binding:13, visibility:GPUShaderStage.FRAGMENT, texture:{sampleType:"float" as const} },
        { binding:14, visibility:GPUShaderStage.FRAGMENT, texture:{sampleType:"depth" as const,viewDimension:"2d-array" as const} },
        { binding:15, visibility:GPUShaderStage.FRAGMENT, sampler:{type:"comparison" as const} },
        { binding:18, visibility:GPUShaderStage.FRAGMENT, texture:{sampleType:"uint" as const} },
        { binding:19, visibility:GPUShaderStage.FRAGMENT, texture:{sampleType:"float" as const} },
        { binding:20, visibility:GPUShaderStage.FRAGMENT, buffer:{} },
        { binding:22, visibility:GPUShaderStage.FRAGMENT,texture:{sampleType:"uint" as const} },
      ] : []),
      { binding: 3, visibility: GPUShaderStage.FRAGMENT, texture: { sampleType: "uint" } },
      { binding:21, visibility:GPUShaderStage.FRAGMENT, texture:{sampleType:"float",viewDimension:"3d"} },
      ...(materialGpu?.layoutEntries ?? []),
      ...[4, 5, 6, 7, 10].map(binding =>
        ({ binding, visibility: GPUShaderStage.FRAGMENT, buffer: { type: "read-only-storage" as const } })),
    ],
  });
  const lightLayout = device.createPipelineLayout({ bindGroupLayouts: [lightingLayout] });
  const module = device.createShaderModule({ label: cityColors ? "Stadtblock" : lagoon ? site.title : "Sprengplatz",
    code: lagoon ? sprengplatzShader + (atlas ? terrainMaterialShader(atlas) : "") + landscapeShader(lagoon.appearance, reduced,quality,diagnostic?.effects)
      + (measure ? plantVisibilityShader + (atlas ? blockMaterialProbeShader : groundMaterialProbeShader) : "")
      : cityColors ? createMeshShader(cityColorWGSL,airShader(false,reduced)) : sprengplatzShader });
  const messages = (await module.getCompilationInfo()).messages.filter(message => message.type === "error");
  if (messages.length) throw new Error(messages.map(message => `${message.lineNum}: ${message.message}`).join("\n"));
  const traceOptions = {
    traceBodies: Number(lightProfile !== "no-bodies" && lightProfile !== "no-rays-or-dirty-history"),
    traceTerrain: Number(lightProfile !== "no-terrain" && lightProfile !== "no-rays-or-dirty-history"),
  };
  const meshPipeline = (layout: GPUPipelineLayout, fragment: string) => device.createRenderPipelineAsync({
      layout,
      vertex: { module, entryPoint: "meshVertex", buffers: vertexBuffers, constants: { lagoonMode: Number(Boolean(lagoon)) } },
      fragment: { module, entryPoint: fragment, targets: [{ format: posFormat }, { format: normalFormat }, { format: planeFormat }] },
      primitive: { cullMode: "back" },
      depthStencil: { format: depthFormat, depthWriteEnabled: true, depthCompare: "less" },
    });
  const [geometry, bodyGeometry, halfLight, compose, drawLoad] = await Promise.all([
    meshPipeline(meshLayout, "meshFragment"),
    materialGpu && meshPipeline(materialGpu.bodyPipelineLayout, "materialBodyFragment"),
    device.createRenderPipelineAsync({
      layout: lightLayout,
      vertex: { module, entryPoint: "fullScreen" },
      fragment: { module, entryPoint: "halfLight", targets: [{ format: lightFormat }],
        constants: {
          lightStride,
          reuseStableLight: Number(!lightProfile),
          ...traceOptions,
          rejectDirtyHistory: Number(lightProfile !== "no-dirty-history" && lightProfile !== "no-rays-or-dirty-history"),
        },
      },
    }),
    device.createRenderPipelineAsync({
      layout: lightLayout,
      vertex: { module, entryPoint: "fullScreen" },
      fragment: { module, entryPoint: lagoon ? "composeLagoon" : "compose",
        constants: { lightStride, ...traceOptions }, targets: [{ format: radianceFormat }] },
    }),
    gpuLoad ? createGpuLoad(device, gpuLoad) : undefined,
  ]);
  const plantLayer = lagoon ? await createPlantLayer(device,posFormat,normalFormat,planeFormat,depthFormat) : undefined;
  const capturePlantVisibility = lagoon && measure
    ? await createPlantVisibilityProbe(device, module, plantBuffers, depthFormat) : undefined;
  let plantVisibility: PlantVisibilityResult | undefined;
  const probeGround=lagoon && measure ? await createGroundMaterialProbe(device,module,lightLayout,
    materialGpu ? site.ground.blockMaterialNames : undefined) : undefined;
  let groundMaterials: GroundMaterialSample[] | undefined;

  const [plantPipeline, waterPipeline] = lagoon ? await Promise.all([
    device.createRenderPipelineAsync({
      label: "Lagoon voxel plants", layout: meshLayout, vertex: { module, entryPoint: "plantVertex", buffers: plantBuffers },
      fragment: { module, entryPoint: "meshFragment", targets: [{ format: posFormat }, { format: normalFormat }, { format: planeFormat }] },
      primitive: { cullMode: "back" },
      depthStencil: { format: depthFormat, depthWriteEnabled: true, depthCompare: "less" },
    }),
    site.water && diagnostic?.effects?.get("wasser") !== "0" && device.createRenderPipelineAsync({
      label: "Lagoon water", layout: lightLayout, vertex: { module, entryPoint: "fullScreen" },
      fragment: { module, entryPoint: "lagoonWater", constants: { lightStride, ...traceOptions }, targets: [{ format: radianceFormat, blend: {
        color: { srcFactor: "src-alpha", dstFactor: "one-minus-src-alpha", operation: "add" },
        alpha: { srcFactor: "one", dstFactor: "one-minus-src-alpha", operation: "add" },
      } }] },
    }),
  ]) : [undefined, undefined];

  const terrain = new Map<string, Mesh>();
  // Landscapes draw adjacent static blocks together. Remeshing replaces only affected pages.
  const landscapePages = new Map<string, Map<string, Float32Array<ArrayBuffer>>>();
  const bodies = new Map<number, Body>();
  const invalidation: Box3[] = [];
  let geometryBundle: GPURenderBundle;
  let bodyMembershipChanged = Boolean(cityGeometry);
  let bodyPosesChanged = false;
  let bindingRevision = -1;
  let buffers: ReturnType<typeof createBuffers> | undefined;
  let resolveGroups: GPUBindGroup[];
  let composedImage: GPUTexture | undefined;
  let composedView: GPUTextureView | undefined;
  let displayGroup: GPUBindGroup;
  let halfGroups: GPUBindGroup[], composeGroups: GPUBindGroup[];
  let frameIndex = 0, inFlight = 0;
  let visibleTerrainMeters = 0;
  let historyValid = false;
  let stationaryFrames = 0;
  const lastEye = new Vector3(), lastForward = new Vector3(), lastRight = new Vector3(), lastUp = new Vector3();
  let lastTangent = 0;
  // Compose cannot bind its own current render attachments as dummy input for the unused bindings.
  const dummy = textureTarget(device, [1, 1], posFormat);
  // Resolve only written timestamps, in submission order, including the optional load pass.
  const rasterStamp = lagoon ? 2 : 0;
  const plantStamp = rasterStamp + 2;
  const resolveStamp = lagoon ? plantStamp + 2 : rasterStamp + 2;
  const lightStamp = resolveStamp + 2;
  const loadStamp = lightStamp + 2;
  const composeStamp = loadStamp + (drawLoad ? 2 : 0);
  const waterStamp = composeStamp + 2;
  const displayStamp = waterPipeline ? waterStamp + 2 : composeStamp + 2;
  const lastStamp = displayStamp + 1;
  const queryCount = lastStamp + 1;
  const queryBytes = queryCount * 8;
  const queries = timed ? device.createQuerySet({ type: "timestamp", count: queryCount }) : undefined;
  const resolved = timed ? device.createBuffer({ size: queryBytes, usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC }) : undefined;
  const readbacks = timed ? [0, 1, 2, 3].map(() => ({
    buffer: device.createBuffer({ size: queryBytes, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST }),
    busy: false,
  })) : [];

  function mesh(data: Float32Array<ArrayBuffer>): Mesh {
    const buffer = device.createBuffer({
      size: data.byteLength, usage: GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST,
    });
    device.queue.writeBuffer(buffer, 0, data);
    return { buffer, quads: data.length / 6 };
  }

  function draw(encoder: GPURenderPassEncoder | GPURenderBundleEncoder, item: Mesh) {
    encoder.setVertexBuffer(0, item.buffer);
    encoder.draw(6, item.quads);
  }

  function terrainBundle() {
    const encoder = device.createRenderBundleEncoder({ colorFormats: [posFormat, normalFormat, planeFormat], depthStencilFormat: depthFormat });
    encoder.setPipeline(geometry);
    encoder.setBindGroup(0, frameGroup);
    encoder.setBindGroup(1, stationaryGroup);
    for (const item of terrain.values()) draw(encoder, item);
    return encoder.finish();
  }

  function drawScene(pass: GPURenderPassEncoder) {
    pass.executeBundles([geometryBundle]);
    pass.setPipeline(geometry);
    pass.setBindGroup(0, frameGroup);
    cityGeometry?.draw(pass);
    if (bodyGeometry && materialGpu && bodies.size) {
      pass.setPipeline(bodyGeometry);
      pass.setBindGroup(0, materialGpu.bodyFrame);
    }
    for (const body of bodies.values()) {
      pass.setBindGroup(1, body.group);
      draw(pass, body.mesh);
    }
    if (bodyGeometry && bodies.size) {
      pass.setPipeline(geometry);
      pass.setBindGroup(0, frameGroup);
    }
  }

  function updateTerrain(projection: TerrainProjection) {
    const { changed, remesh } = projection.drain();
    if (!changed.length && geometryBundle) return;
    for (const block of changed) {
      const min = new Vector3(...block.coordinates).multiplyScalar(blockMeters);
      invalidation.push(new Box3(min, min.clone().addScalar(blockMeters)));
      voxelLighting.updateBlock(block);
    }
    const dirtyPages = new Set<string>();
    for (const block of remesh) {
      const faces = projection.mesh(block);
      if (!lagoon) {
        terrain.get(block.key)?.buffer.destroy();
        terrain.delete(block.key);
        if (faces.length) terrain.set(block.key, mesh(faces));
        continue;
      }
      const pageKey = block.coordinates.map(value => Math.floor(value / 4)).join(",");
      let page = landscapePages.get(pageKey);
      if (!page) {
        if (!faces.length) continue;
        page = new Map();
        landscapePages.set(pageKey, page);
      }
      if (faces.length) page.set(block.key, faces);
      else page.delete(block.key);
      dirtyPages.add(pageKey);
    }
    for (const pageKey of dirtyPages) {
      const page = landscapePages.get(pageKey)!;
      terrain.get(pageKey)?.buffer.destroy();
      terrain.delete(pageKey);
      if (!page.size) {
        landscapePages.delete(pageKey);
        continue;
      }
      let length = 0;
      for (const faces of page.values()) length += faces.length;
      const merged = new Float32Array(length);
      let offset = 0;
      for (const faces of page.values()) {
        merged.set(faces, offset);
        offset += faces.length;
      }
      terrain.set(pageKey, mesh(merged));
    }
    geometryBundle = terrainBundle();
    coreShadowDirty = true;
  }

  function updateBodies({ bodyIds, bodyOrigins, bodyOffsets, bodyCells, bodyMaterials, removedIds }: Changes) {
    for (const id of removedIds) {
      const body = bodies.get(id);
      if (body) {
        invalidation.push(body.bounds);
        body.mesh.buffer.destroy();
        body.object.destroy();
        body.materials?.destroy();
        bodies.delete(id);
        bodyMembershipChanged = true;
      }
    }
    for (const [index, id] of bodyIds.entries()) {
      const cells = bodyCells.subarray(bodyOffsets[index] * 3, bodyOffsets[index + 1] * 3);
      if (!cells.length) continue;
      const { faces, bounds, bits, size } = bodyMesh(cells, cityColors ? bodyMaterials?.subarray(bodyOffsets[index], bodyOffsets[index + 1]) : undefined);
      const object = uniform(materialGpu ? 64 : 32);
      const [x, y, z] = bodyOrigins.subarray(index * 3, index * 3 + 3);
      const position = new Vector3(x, y, z).multiplyScalar(cellMeters);
      const pose = new Float32Array([...position, 1, 0, 0, 0, 1]);
      device.queue.writeBuffer(object, 0, pose);
      if (materialGpu && !bodyMaterials) throw new Error("Missing body cell materials");
      const bodyMaterial = materialGpu?.bindBody(object, cells, bodyMaterials!.subarray(bodyOffsets[index], bodyOffsets[index + 1]),
        bounds.min.toArray().map(value => value / cellMeters) as Cell, size);
      const worldBounds = bounds.clone().translate(position);
      invalidation.push(worldBounds);
      bodies.set(id, { mesh: mesh(faces), object, group: bodyMaterial?.group ?? bindUniform(object), materials: bodyMaterial?.materials, localBounds: bounds,
        bounds: worldBounds, pose, bits, size, bitOffset: 0 });
      bodyMembershipChanged = true;
    }
  }

  function updatePoses({ ids, poses }: Poses) {
    for (const [index, id] of ids.entries()) {
      const body = bodies.get(id);
      if (!body) continue;
      const values = poses.subarray(index * 7, index * 7 + 7);
      if (!updateCasterPose(body, values, invalidation)) continue;
      device.queue.writeBuffer(body.object, 0, body.pose);
      bodyPosesChanged = true;
    }
  }

  function resize(width: number, height: number) {
    if (buffers && width === canvas.width && height === canvas.height) return;
    canvas.width = width;
    canvas.height = height;
    buffers?.destroy();
    buffers = createBuffers(device, width, height, Boolean(measure && lagoon), lightFormat, lightStride);
    displayGroup = device.createBindGroup({ layout: display.getBindGroupLayout(0),
      entries: [{ binding: 0, resource: buffers.radiance.view }] });
    const { sets, rawPosition, plane } = buffers;
    resolveGroups = sets.map((current, index) => {
      const previous = sets[1 - index];
      return device.createBindGroup({ layout: resolveLayout, entries: [
        { binding: 0, resource: { buffer: frame } },
        ...[rawPosition, current.normal, current.depth, previous.position, previous.normal, previous.depth, current.position, plane]
          .map((target, i) => ({ binding: i + 1, resource: target.view })),
      ] });
    });
    if (cacheScene) {
      composedImage?.destroy();
      composedImage = device.createTexture({ label: "Cached scene for repeated presentation",
        size: [width, height], format, viewFormats: [displayFormat], usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_SRC });
      composedView = composedImage.createView({ format: displayFormat });
    }
    historyValid = false;
    bindingRevision = -1;
  }

  function bindLighting() {
    const lightingGroup = (index: number, half: boolean) => {
      const current = buffers!.sets[index], previous = buffers!.sets[1 - index];
      return device.createBindGroup({
        layout: lightingLayout,
        entries: [
          { binding: 0, resource: { buffer: frame } },
          { binding: 1, resource: current.position.view }, { binding: 2, resource: current.normal.view },
          { binding: 3, resource: half ? previous.light.view : current.light.view },
          { binding:21,resource:airTexture.createView() },
          ...voxelLighting.bindings(),
          ...(materialGpu?.entries ?? []),
          ...(lagoon ? [{ binding:11, resource:lagoon.sky.view }, { binding:12, resource:lagoon.sky.sampler },
            { binding:13, resource:lagoon.canopy.view },{binding:14,resource:shadows!.view},
            {binding:15,resource:shadows!.sampler}, {binding:18,resource:waterTexture!.createView()},
            {binding:19,resource:cloudMap!.createView()},{binding:20,resource:{buffer:skyState!}},
            {binding:22,resource:films!.createView()}] : []),
          { binding: 8, resource: half ? previous.position.view : dummy.view },
          { binding: 9, resource: half ? previous.normal.view : dummy.view },
        ],
      });
    };
    halfGroups = [lightingGroup(0, true), lightingGroup(1, true)];
    composeGroups = [lightingGroup(0, false), lightingGroup(1, false)];
  }


  function blit(encoder: GPUCommandEncoder, texture: GPUTexture) {
    encoder.copyTextureToTexture({ texture }, { texture: context!.getCurrentTexture() }, [canvas.width, canvas.height]);
  }

  function submit(encoder: GPUCommandEncoder) {
    device.queue.submit([encoder.finish()]);
    const submittedAt = clockMs();
    inFlight++;
    const done = device.queue.onSubmittedWorkDone().then(() => clockMs()).finally(() => inFlight--);
    return { submittedAt, done };
  }

  function repeatPresent() {
    if (!composedImage || inFlight >= queueLimit) return;
    const encoder = device.createCommandEncoder({ label: "Repeat cached scene" });
    blit(encoder, composedImage);
    return submit(encoder);
  }

  function render(view: View, { recordGpuTime = measure, inspect = false, waterTime, exportLandMask = false, particleStep }: {
    recordGpuTime?: boolean; inspect?: boolean; waterTime?: number; exportLandMask?: boolean; particleStep?: number;
  } = {}) {
    const width = Math.max(1, Math.min(device.limits.maxTextureDimension2D, Math.round(canvas.clientWidth * devicePixelRatio)));
    const height = Math.max(1, Math.min(device.limits.maxTextureDimension2D, Math.round(canvas.clientHeight * devicePixelRatio)));
    resize(width, height);
    const index = frameIndex % 2;
    const newSun=weather && lastMinute!==weather.minute ? weather.sun : undefined;
    if(rainView?.wind && lagoon?.movePlants(rainView.tick,rainView.wind)){
      plantRevision++;
      coreShadowDirty=true;
    }
    if(rainView && rainRevision!==rainView.revision){
      device.queue.writeTexture({texture:films!},rainView.pixels,{bytesPerRow:8192},[512,512]);
      rainRevision=rainView.revision;
    }
    if(weather) {
      if(newSun) {
        lastMinute=weather.minute;
        sunDirection.set(newSun[0],newSun[1],newSun[2]);
        coreShadowDirty=true;
      }
      device.queue.writeBuffer(skyState!,0,weather.state);
      if(cloudRevision!==weather.revision) {
        device.queue.writeTexture({texture:cloudMap!},weather.sky,{bytesPerRow:256},[64,64]);
        cloudRevision=weather.revision;
      }
    }
    const useHistory = !newSun && historyValid && lastEye.equals(view.eye) && lastForward.equals(view.forward) &&
      lastRight.equals(view.right) && lastUp.equals(view.up) && lastTangent === view.tangent;
    stationaryFrames = useHistory ? stationaryFrames + 1 : 0;
    const dirty = useHistory ? invalidation : [];
    // The first stationary frame can switch from direct geometry to a cached G-buffer.
    const historyMode = !useHistory ? 0 : stationaryFrames === 1 || bodyPosesChanged || bodyMembershipChanged || dirty.length ? 2 : 1;
    const lightBodies = cityGeometry?.casters ?? [...bodies.values()];
    const lightingRevision = voxelLighting.upload(lightBodies, bodyMembershipChanged, bodyPosesChanged, dirty);
    if (waterView) waterView.upload(device, waterTexture!, false);
    if(airView && airRevision!==airView.revision){
      device.queue.writeTexture({texture:airTexture},airView.field,{bytesPerRow:512,rowsPerImage:32},[128,32,128]);
      airRevision=airView.revision;
    }
    frameData.set([...view.eye, lagoon ? waterTime ?? 0 : 0, ...view.right, waterView ? Math.max(.125, waterView.maxY) : 0, ...view.up, airView?.fog??0, ...view.forward, Number(Boolean(airView?.suspended)),
      width, height, view.tangent, width / height, ...sunDirection, 0,
      stationaryFrames % 4, historyMode, lightBodies.length, dirty.length]);
    bodyMembershipChanged = false;
    bodyPosesChanged = false;
    invalidation.length = 0;
    if (bindingRevision !== lightingRevision) {
      bindLighting();
      bindingRevision = lightingRevision;
    }
    device.queue.writeBuffer(frame, 0, frameData);
    const { rawPosition, plane } = buffers!;
    const { position, normal, depth, light } = buffers!.sets[index];
    const encoder = device.createCommandEncoder();
    const readback = recordGpuTime ? readbacks.find(slot => !slot.busy) : undefined;
    const timestamps = (first: number) => readback && queries ? {
      timestampWrites: { querySet: queries, beginningOfPassWriteIndex: first, endOfPassWriteIndex: first + 1 },
    } : {};
    const attachment = (view: GPUTextureView) => ({ view, loadOp: "clear" as const, storeOp: "store" as const });
    const redrawShadow = Boolean(shadows && coreShadowDirty);
    if (shadows && redrawShadow) {
      shadows.updateCore(encoder,pass=>{for(const item of terrain.values()) draw(pass,item);},readback ? queries : undefined,newSun);
      coreShadowDirty = false;
    }
    const firstStamp = redrawShadow ? 0 : rasterStamp;
    const geometryPass = encoder.beginRenderPass({
      colorAttachments: [attachment(rawPosition.view), attachment(normal.view),
        { ...attachment(plane.view), clearValue: { r: -1e30, g: 0, b: 0, a: 0 } }],
      depthStencilAttachment: {
        view: depth.view, depthClearValue: 1, depthLoadOp: "clear", depthStoreOp: "store",
      }, ...timestamps(rasterStamp),
    });
    drawScene(geometryPass);
    const viewKey=plantLayer ? [...view.eye,...view.forward,...view.right,...view.up,view.tangent,width,height,plantRevision].join(",") : "";
    if (lagoon && farGroup && !plantLayer?.canReuseView(viewKey)) {
      geometryPass.setBindGroup(1, farGroup);
      lagoon.drawFar(geometryPass, view, width/height);
    }
    geometryPass.end();
    const probeThisFrame = (frameIndex === 3 || inspect) && capturePlantVisibility !== undefined;
    if (lagoon && plantPipeline && plantLayer) {
      const drawVegetation=(pass:GPURenderPassEncoder)=>{
        pass.setPipeline(plantPipeline);pass.setBindGroup(0,frameGroup);pass.setBindGroup(1,stationaryGroup);
        lagoon.drawPlants(pass,view,width/height);
      };
      const stamp=readback && queries ? {querySet:queries,beginningOfPassWriteIndex:plantStamp} : undefined;
      const mode=plantLayer.prepare(encoder,viewKey,width,height,pass=>{
        pass.setPipeline(geometry);pass.setBindGroup(0,frameGroup);pass.setBindGroup(1,farGroup!);
        lagoon.drawFar(pass,view,width/height);
        drawVegetation(pass);
      },stamp);
      const plantPass = encoder.beginRenderPass({ label:"Lagoon plants",
        colorAttachments: [rawPosition.view, normal.view, plane.view].map(view => ({view,loadOp:"load" as const,storeOp:"store" as const})),
        depthStencilAttachment: {view:depth.view,depthLoadOp:"load",depthStoreOp:"store"},
        ...(mode==="built" && queries && readback ? {timestampWrites:{querySet:queries,endOfPassWriteIndex:plantStamp+1}} : timestamps(plantStamp)),
      });
      if(mode==="direct") drawVegetation(plantPass);
      else plantLayer.restore(plantPass);
      plantPass.end();
    }
    const resolve = encoder.beginComputePass({ label: "Resolve surface positions", ...timestamps(resolveStamp) });
    resolve.setPipeline(resolvePipeline);
    resolve.setBindGroup(0, resolveGroups[index]);
    resolve.dispatchWorkgroups(Math.ceil(width / 8), Math.ceil(height / 8));
    resolve.end();
    const lightPass = encoder.beginRenderPass({ colorAttachments: [attachment(light.view)], ...timestamps(lightStamp) });
    lightPass.setPipeline(halfLight);
    lightPass.setBindGroup(0, halfGroups[index]);
    lightPass.draw(3);
    lightPass.end();
    drawLoad?.(encoder, timestamps(loadStamp).timestampWrites);
    const linearView = buffers!.radiance.view;
    const composePass = encoder.beginRenderPass({
      colorAttachments: [attachment(linearView)], ...timestamps(composeStamp),
    });
    composePass.setPipeline(chart || compose);
    if (!chart) composePass.setBindGroup(0, composeGroups[index]);
    composePass.draw(3);
    if (!waterPipeline && !chart && particleStep !== undefined) particles.draw(composePass, view, particleStep, width, height);
    composePass.end();
    if (waterPipeline) {
      const water = encoder.beginRenderPass({ label: "Lagoon water",
        colorAttachments:[{view:linearView,loadOp:"load",storeOp:"store"}], ...timestamps(waterStamp) });
      if (!chart) {
        water.setPipeline(waterPipeline);
        water.setBindGroup(0,composeGroups[index]);
        water.draw(3);
        if (particleStep !== undefined) particles.draw(water, view, particleStep, width, height);
      }
      water.end();
    }
    const targetView = composedView ?? context!.getCurrentTexture().createView({ format: displayFormat });
    const displayPass = encoder.beginRenderPass({ label: "Display transform",
      colorAttachments: [attachment(targetView)], ...timestamps(displayStamp) });
    displayPass.setPipeline(display);
    displayPass.setBindGroup(0, displayGroup);
    displayPass.draw(3);
    displayPass.end();
    if (composedImage) blit(encoder, composedImage);
    if (readback && queries && resolved) {
      readback.busy = true;
      const written = queryCount-firstStamp;
      encoder.resolveQuerySet(queries, firstStamp, written, resolved, 0);
      encoder.copyBufferToBuffer(resolved, 0, readback.buffer, firstStamp*8, written*8);
    }
    // A one-time read of G-buffer scanlines verifies actual visible terrain distance.
    const rowBytes = Math.ceil(width*16/256)*256;
    const rows = Math.ceil(height/16);
    const sightProbe = lagoon && measure && frameIndex === 3
      ? device.createBuffer({size: rows*rowBytes, usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ}) : undefined;
    if (sightProbe) {
      for (let row=0; row<rows; row++) {
        encoder.copyTextureToBuffer({texture:position.texture,origin:[0,row*16]},
          {buffer:sightProbe,offset:row*rowBytes,bytesPerRow:rowBytes},[width,1]);
      }
    }
    const readGround=probeThisFrame && probeGround ? probeGround(encoder,width,height,composeGroups[index]) : undefined;
    const readPlantVisibility = probeThisFrame && lagoon && capturePlantVisibility
      ? capturePlantVisibility(encoder, width, height, frame, depth.view, position.view, lagoon.probeGroves(), view, exportLandMask)
      : undefined;
    const result = submit(encoder);
    if(readGround) void readGround().then(result=>{groundMaterials=result;}).catch(error=>fail(String(error)));
    if (readPlantVisibility) {
      void readPlantVisibility().then(result => { plantVisibility = result; }).catch(error => fail(String(error)));
    }
    if (sightProbe) {
      const eye = view.eye.clone();
      void sightProbe.mapAsync(GPUMapMode.READ).then(() => {
        const data = new Float32Array(sightProbe.getMappedRange());
        for (let row=0; row<rows; row++) {
          for (let x=0; x<width; x++) {
            const i=row*rowBytes/4+x*4;
            if (data[i+3] === 2) visibleTerrainMeters = Math.max(visibleTerrainMeters,
              Math.hypot(data[i]-eye.x, data[i+1]-eye.y, data[i+2]-eye.z));
          }
        }
        sightProbe.unmap();
      }).catch(error => fail(String(error))).finally(() => sightProbe.destroy());
    }
    const gpu = readback?.buffer.mapAsync(GPUMapMode.READ).then((): GpuTimes => {
      const times = new BigUint64Array(readback.buffer.getMappedRange());
      const ms = (start: number, end: number) => Number(times[end] - times[start]) / 1e6;
      const result = { frameMs: ms(firstStamp, lastStamp), rasterMs: ms(rasterStamp, rasterStamp+1), resolveMs: ms(resolveStamp, resolveStamp + 1),
        halfLightMs: ms(lightStamp, lightStamp + 1),
        ...(shadows ? {shadowUpdateMs:redrawShadow ? ms(0,1) : 0} : {}),
        composeMs: ms(composeStamp, composeStamp + 1), displayMs: ms(displayStamp, lastStamp),
        ...(lagoon ? { plantsMs: ms(plantStamp, plantStamp + 1), waterMs: waterPipeline ? ms(waterStamp, waterStamp + 1) : 0 } : {}),
        ...(drawLoad ? { loadMs: ms(loadStamp, loadStamp + 1) } : {}) };
      readback.buffer.unmap();
      return result;
    }).finally(() => { readback.busy = false; });
    historyValid = true;
    lastEye.copy(view.eye);
    lastForward.copy(view.forward);
    lastRight.copy(view.right);
    lastUp.copy(view.up);
    lastTangent = view.tangent;
    frameIndex++;
    return { ...result, gpu };
  }

  return {
    adapterInfo, render, repeatPresent, updateTerrain, updateBodies, updatePoses, addParticles: particles.add,
    useWeather(view: WeatherView) {weather=view;},
    interception:()=>lagoon?.interception(),
    useRain(view:RainView){rainView=view;},
    useAir(view: AirView) {airView=view;},
    useWater(view: WaterView) {
      if (!waterTexture || !site.water) throw Error("Wasser ohne Küstenstandort");
      waterView = view;
      view.upload(device, waterTexture, true);
    },
    updateMaterialBlocks(changes: Changes) { materialGpu?.update(changes); },
    updateToyPose(index: number, pose: Float32Array) {
      if (cityGeometry?.updateToyPose(index,pose,invalidation)) bodyPosesChanged = true;
    },
    dispose() {
      cityGeometry?.dispose();
      context.unconfigure();
      device.destroy();
    },
    lagoonStats() {
      if (!lagoon) return undefined;
      const pixels=canvas.width*canvas.height;
      const halfPixels=Math.ceil(canvas.width/lightStride)*Math.ceil(canvas.height/lightStride);
      const targets=buffers ? 84*pixels + 8*halfPixels + (composedImage ? 4*pixels : 0) : 0;
      let bytes=targets+frame.size+stationaryObject.size+(farObject?.size??0)+16+lagoon.sky.bytes+lagoon.canopy.bytes+
        lagoon.stats.geometryBytes+lagoon.stats.plantBytes+(resolved?.size??0)+readbacks.reduce((sum,r)=>sum+r.buffer.size,0);
      for(const item of terrain.values()) bytes+=item.buffer.size;
      for(const item of bodies.values()) bytes+=item.mesh.buffer.size+item.object.size+(item.materials?.size??0);
      for(const entry of voxelLighting.bindings()) bytes+=entry.resource.buffer.size;
      return { ...lagoon.stats, quality, gpuBytes:bytes+16*waterSize**2+16480+512*512*16+128*32*128*4+shadows!.bytes+(plantLayer?.bytes??0)+(materialGpu?.bytes??0), visibleTerrainMeters, plantVisibility, groundMaterials,
        shadowResolution:shadows!.size, staticShadowGpuMs:shadows!.staticGpuMs, lightStride, ambientDirections:reduced ? 4 : 8 };
    },
    canRender: () => inFlight < queueLimit,
  };
}
