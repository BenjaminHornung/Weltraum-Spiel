import { Box3, Matrix4, Quaternion, Vector3 } from "three";
import { blockSize, cellMeters, clockMs, type Changes, type Poses } from "./protocol";
import { bodyMesh, type TerrainProjection } from "./terrain";
import { sprengplatzShader } from "./shaders";
import { createVoxelLighting, type VoxelBody } from "./voxelLighting";
import { createGpuLoad } from "./gpuLoad";

interface Mesh {
  buffer: GPUBuffer;
  quads: number;
}

interface Body extends VoxelBody {
  mesh: Mesh;
  object: GPUBuffer;
  group: GPUBindGroup;
  historyPose: Float32Array;
  historyBounds: Box3;
  radiusFromOrigin: number;
}

export interface View {
  eye: Vector3;
  right: Vector3;
  up: Vector3;
  forward: Vector3;
  tangent: number;
}

export interface GpuTimes { frameMs: number; rasterMs: number; halfLightMs: number; composeMs: number; loadMs?: number }

const vertexBuffers: GPUVertexBufferLayout[] = [{
  arrayStride: 24, stepMode: "instance",
  attributes: [{ shaderLocation: 0, offset: 0, format: "float32x4" },
    { shaderLocation: 1, offset: 16, format: "float32x2" }],
}];
const posFormat = "rgba32float";
const normalFormat = "rgba16float";
const lightFormat = "r32uint";
const depthFormat = "depth24plus";
const sun = new Vector3(-0.62, 0.61, 0.49).normalize();
const blockMeters = blockSize * cellMeters;
const unitScale = new Vector3(1, 1, 1);
const historyMovementLimit = 0.0005;

function moveBeyondHistoryLimit(position: Vector3, rotation: Quaternion, body: Body) {
  const pose = body.historyPose;
  const translation = Math.hypot(position.x - pose[0], position.y - pose[1], position.z - pose[2]);
  const { x, y, z, w } = rotation;
  const chord = Math.min(Math.hypot(x - pose[4], y - pose[5], z - pose[6], w - pose[7]),
    Math.hypot(x + pose[4], y + pose[5], z + pose[6], w + pose[7]));
  return translation + 2 * chord * body.radiusFromOrigin >= historyMovementLimit;
}

function textureTarget(device: GPUDevice, size: GPUExtent3D, format: GPUTextureFormat) {
  const texture = device.createTexture({
    size, format, usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING,
  });
  return { texture, view: texture.createView() };
}

function createBuffers(device: GPUDevice, width: number, height: number) {
  const fullSize = [width, height];
  const halfSize = [Math.ceil(width / 2), Math.ceil(height / 2)];
  const sets = [0, 1].map(() => ({
    position: textureTarget(device, fullSize, posFormat),
    normal: textureTarget(device, fullSize, normalFormat),
    light: textureTarget(device, halfSize, lightFormat),
  }));
  const depth = textureTarget(device, fullSize, depthFormat);
  return {
    sets, depth,
    destroy() {
      depth.texture.destroy();
      for (const { position, normal, light } of sets) {
        position.texture.destroy();
        normal.texture.destroy();
        light.texture.destroy();
      }
    },
  };
}

export type LightProfile = "no-bodies" | "no-terrain" | "no-dirty-history" | "no-rays-or-dirty-history";

export async function createRenderer(canvas: HTMLCanvasElement, measure: boolean, fail: (message: string) => void,
  powerPreference?: GPUPowerPreference, cacheScene = false,
  diagnostic?: { lightProfile?: LightProfile; gpuLoad?: number; queueLimit?: 1 | 2 }) {
  const { lightProfile, gpuLoad, queueLimit = 2 } = diagnostic ?? {};
  const adapter = await navigator.gpu?.requestAdapter(powerPreference ? { powerPreference } : undefined);
  if (!adapter) throw new Error("WebGPU-Adapter fehlt.");
  const timed = measure && adapter.features.has("timestamp-query");
  const device = await adapter.requestDevice({ requiredFeatures: timed ? ["timestamp-query"] : [] });
  const { vendor, device: deviceId, architecture, description, isFallbackAdapter } = adapter.info;
  const adapterInfo = { vendor, device: deviceId, architecture, description, isFallbackAdapter, timestampQuery: timed };
  const context = canvas.getContext("webgpu");
  if (!context) throw new Error("WebGPU-Canvas fehlt.");
  const format = navigator.gpu.getPreferredCanvasFormat();
  context.configure({ device, format, alphaMode: "opaque",
    ...(cacheScene ? { usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_DST } : {}) });
  device.addEventListener("uncapturederror", event => fail(event.error.message));
  void device.lost.then(info => { if (info.reason !== "destroyed") fail(info.message); });

  const frameData = new Float32Array(28);
  const uniform = (size: number) => device.createBuffer({ size, usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST });
  const frame = uniform(frameData.byteLength);
  const voxelLighting = createVoxelLighting(device);
  const uniformLayout = device.createBindGroupLayout({
    entries: [{ binding: 0, visibility: GPUShaderStage.VERTEX, buffer: { type: "uniform" } }],
  });
  const bindUniform = (buffer: GPUBuffer) => device.createBindGroup({
    layout: uniformLayout, entries: [{ binding: 0, resource: { buffer } }],
  });
  const frameGroup = bindUniform(frame);
  const stationaryObject = uniform(32);
  device.queue.writeBuffer(stationaryObject, 0, new Float32Array([0, 0, 0, 0, 0, 0, 0, 1]));
  const stationaryGroup = bindUniform(stationaryObject);
  const meshLayout = device.createPipelineLayout({ bindGroupLayouts: [uniformLayout, uniformLayout] });
  const lightingLayout = device.createBindGroupLayout({
    entries: [
      { binding: 0, visibility: GPUShaderStage.FRAGMENT, buffer: {} },
      ...[1, 2, 8, 9].map(binding =>
        ({ binding, visibility: GPUShaderStage.FRAGMENT, texture: { sampleType: "unfilterable-float" as const } })),
      { binding: 3, visibility: GPUShaderStage.FRAGMENT, texture: { sampleType: "uint" } },
      ...[4, 5, 6, 7, 10].map(binding =>
        ({ binding, visibility: GPUShaderStage.FRAGMENT, buffer: { type: "read-only-storage" as const } })),
    ],
  });
  const lightLayout = device.createPipelineLayout({ bindGroupLayouts: [lightingLayout] });
  const module = device.createShaderModule({ label: "Sprengplatz", code: sprengplatzShader });
  const messages = (await module.getCompilationInfo()).messages.filter(message => message.type === "error");
  if (messages.length) throw new Error(messages.map(message => `${message.lineNum}: ${message.message}`).join("\n"));
  const traceOptions = {
    traceBodies: Number(lightProfile !== "no-bodies" && lightProfile !== "no-rays-or-dirty-history"),
    traceTerrain: Number(lightProfile !== "no-terrain" && lightProfile !== "no-rays-or-dirty-history"),
  };
  const [geometry, halfLight, compose, drawLoad] = await Promise.all([
    device.createRenderPipelineAsync({
      layout: meshLayout,
      vertex: { module, entryPoint: "meshVertex", buffers: vertexBuffers },
      fragment: { module, entryPoint: "meshFragment", targets: [{ format: posFormat }, { format: normalFormat }] },
      primitive: { cullMode: "back" },
      depthStencil: { format: depthFormat, depthWriteEnabled: true, depthCompare: "less" },
    }),
    device.createRenderPipelineAsync({
      layout: lightLayout,
      vertex: { module, entryPoint: "fullScreen" },
      fragment: { module, entryPoint: "halfLight", targets: [{ format: lightFormat }],
        constants: {
          ...traceOptions,
          rejectDirtyHistory: Number(lightProfile !== "no-dirty-history" && lightProfile !== "no-rays-or-dirty-history"),
        },
      },
    }),
    device.createRenderPipelineAsync({
      layout: lightLayout,
      vertex: { module, entryPoint: "fullScreen" },
      fragment: { module, entryPoint: "compose", targets: [{ format }], constants: traceOptions },
    }),
    gpuLoad ? createGpuLoad(device, gpuLoad) : undefined,
  ]);

  const terrain = new Map<string, Mesh>();
  const bodies = new Map<number, Body>();
  const invalidation: Box3[] = [];
  let geometryBundle: GPURenderBundle;
  let bodyMembershipChanged = false;
  let bodyPosesChanged = false;
  let bindingRevision = -1;
  let buffers: ReturnType<typeof createBuffers> | undefined;
  let composedImage: GPUTexture | undefined;
  let composedView: GPUTextureView | undefined;
  let halfGroups: GPUBindGroup[], composeGroups: GPUBindGroup[];
  let frameIndex = 0, inFlight = 0;
  let historyValid = false;
  const lastEye = new Vector3(), lastForward = new Vector3(), lastRight = new Vector3(), lastUp = new Vector3();
  let lastTangent = 0;
  // Compose cannot bind its own current render attachments as dummy input for the unused bindings.
  const dummy = textureTarget(device, [1, 1], posFormat);
  const queryCount = drawLoad ? 8 : 6;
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
    const encoder = device.createRenderBundleEncoder({ colorFormats: [posFormat, normalFormat], depthStencilFormat: depthFormat });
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
    for (const body of bodies.values()) {
      pass.setBindGroup(1, body.group);
      draw(pass, body.mesh);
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
    for (const block of remesh) {
      terrain.get(block.key)?.buffer.destroy();
      terrain.delete(block.key);
      const faces = projection.mesh(block);
      if (faces.length) terrain.set(block.key, mesh(faces));
    }
    geometryBundle = terrainBundle();
  }

  function updateBodies({ bodyIds, bodyOrigins, bodyOffsets, bodyCells, removedIds }: Changes) {
    for (const id of removedIds) {
      const body = bodies.get(id);
      if (body) {
        invalidation.push(body.historyBounds.clone().union(body.bounds).expandByScalar(historyMovementLimit));
        body.mesh.buffer.destroy();
        body.object.destroy();
        bodies.delete(id);
        bodyMembershipChanged = true;
      }
    }
    for (const [index, id] of bodyIds.entries()) {
      const cells = bodyCells.subarray(bodyOffsets[index] * 3, bodyOffsets[index + 1] * 3);
      if (!cells.length) continue;
      const { faces, bounds, bits, size } = bodyMesh(cells);
      const object = uniform(32);
      const [x, y, z] = bodyOrigins.subarray(index * 3, index * 3 + 3);
      const position = new Vector3(x, y, z).multiplyScalar(cellMeters);
      const pose = new Float32Array([...position, 1, 0, 0, 0, 1]);
      device.queue.writeBuffer(object, 0, pose);
      const worldBounds = bounds.clone().translate(position);
      invalidation.push(worldBounds.clone());
      const radiusFromOrigin = Math.hypot(Math.max(Math.abs(bounds.min.x), Math.abs(bounds.max.x)),
        Math.max(Math.abs(bounds.min.y), Math.abs(bounds.max.y)), Math.max(Math.abs(bounds.min.z), Math.abs(bounds.max.z)));
      bodies.set(id, { mesh: mesh(faces), object, group: bindUniform(object), localBounds: bounds,
        bounds: worldBounds, pose, historyPose: pose.slice(), historyBounds: worldBounds.clone(), radiusFromOrigin,
        bits, size, bitOffset: 0 });
      bodyMembershipChanged = true;
    }
  }

  function updatePoses({ ids, poses }: Poses) {
    const position = new Vector3(), rotation = new Quaternion(), transform = new Matrix4();
    for (const [index, id] of ids.entries()) {
      const body = bodies.get(id);
      if (!body) continue;
      const values = poses.subarray(index * 7, index * 7 + 7);
      const { pose } = body;
      if (values.every((value, axis) => value === pose[axis < 3 ? axis : axis + 1])) continue;
      position.fromArray(values);
      rotation.fromArray(values, 3);
      body.bounds.copy(body.localBounds).applyMatrix4(transform.compose(position, rotation, unitScale));
      pose.set(values.subarray(0, 3));
      pose.set(values.subarray(3), 4);
      device.queue.writeBuffer(body.object, 0, pose);
      bodyPosesChanged = true;
      // Accumulate drift against the last invalidated pose. Raster and ray geometry both keep the exact pose.
      if (moveBeyondHistoryLimit(position, rotation, body)) {
        invalidation.push(body.historyBounds.clone().expandByScalar(historyMovementLimit), body.bounds.clone());
        body.historyBounds.copy(body.bounds);
        body.historyPose.set(pose);
      }
    }
  }

  function resize(width: number, height: number) {
    if (buffers && width === canvas.width && height === canvas.height) return;
    canvas.width = width;
    canvas.height = height;
    buffers?.destroy();
    buffers = createBuffers(device, width, height);
    if (cacheScene) {
      composedImage?.destroy();
      composedImage = device.createTexture({ label: "Cached scene for repeated presentation",
        size: [width, height], format, usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_SRC });
      composedView = composedImage.createView();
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
          ...voxelLighting.bindings(),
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

  function render(view: View) {
    const width = Math.max(1, Math.min(device.limits.maxTextureDimension2D, Math.round(canvas.clientWidth * devicePixelRatio)));
    const height = Math.max(1, Math.min(device.limits.maxTextureDimension2D, Math.round(canvas.clientHeight * devicePixelRatio)));
    resize(width, height);
    const index = frameIndex % 2;
    const useHistory = historyValid && lastEye.equals(view.eye) && lastForward.equals(view.forward) &&
      lastRight.equals(view.right) && lastUp.equals(view.up) && lastTangent === view.tangent;
    const dirty = useHistory ? invalidation : [];
    const historyMode = !useHistory ? 0 : bodyPosesChanged || bodyMembershipChanged || dirty.length ? 2 : 1;
    const lightingRevision = voxelLighting.upload([...bodies.values()], bodyMembershipChanged, bodyPosesChanged, dirty);
    frameData.set([...view.eye, 0, ...view.right, 0, ...view.up, 0, ...view.forward, 0,
      width, height, view.tangent, width / height, ...sun, 0,
      frameIndex % 4, historyMode, bodies.size, dirty.length]);
    bodyMembershipChanged = false;
    bodyPosesChanged = false;
    invalidation.length = 0;
    if (bindingRevision !== lightingRevision) {
      bindLighting();
      bindingRevision = lightingRevision;
    }
    device.queue.writeBuffer(frame, 0, frameData);
    const { position, normal, light } = buffers!.sets[index];
    const encoder = device.createCommandEncoder();
    const readback = readbacks.find(slot => !slot.busy);
    const timestamps = (first: number) => readback && queries ? {
      timestampWrites: { querySet: queries, beginningOfPassWriteIndex: first, endOfPassWriteIndex: first + 1 },
    } : {};
    const attachment = (view: GPUTextureView) => ({ view, loadOp: "clear" as const, storeOp: "store" as const });
    const geometryPass = encoder.beginRenderPass({
      colorAttachments: [attachment(position.view), attachment(normal.view)],
      depthStencilAttachment: {
        view: buffers!.depth.view, depthClearValue: 1, depthLoadOp: "clear", depthStoreOp: "discard",
      }, ...timestamps(0),
    });
    drawScene(geometryPass);
    geometryPass.end();
    const lightPass = encoder.beginRenderPass({ colorAttachments: [attachment(light.view)], ...timestamps(2) });
    lightPass.setPipeline(halfLight);
    lightPass.setBindGroup(0, halfGroups[index]);
    lightPass.draw(3);
    lightPass.end();
    drawLoad?.(encoder, timestamps(6).timestampWrites);
    const composePass = encoder.beginRenderPass({
      colorAttachments: [attachment(composedView ?? context!.getCurrentTexture().createView())], ...timestamps(4),
    });
    composePass.setPipeline(compose);
    composePass.setBindGroup(0, composeGroups[index]);
    composePass.draw(3);
    composePass.end();
    if (composedImage) blit(encoder, composedImage);
    if (readback && queries && resolved) {
      readback.busy = true;
      encoder.resolveQuerySet(queries, 0, queryCount, resolved, 0);
      encoder.copyBufferToBuffer(resolved, 0, readback.buffer, 0, queryBytes);
    }
    const result = submit(encoder);
    const gpu = readback?.buffer.mapAsync(GPUMapMode.READ).then((): GpuTimes => {
      const times = new BigUint64Array(readback.buffer.getMappedRange());
      const ms = (start: number, end: number) => Number(times[end] - times[start]) / 1e6;
      const result = { frameMs: ms(0, 5), rasterMs: ms(0, 1), halfLightMs: ms(2, 3), composeMs: ms(4, 5),
        ...(drawLoad ? { loadMs: ms(6, 7) } : {}) };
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
    adapterInfo, render, repeatPresent, updateTerrain, updateBodies, updatePoses,
    canRender: () => inFlight < queueLimit,
  };
}
