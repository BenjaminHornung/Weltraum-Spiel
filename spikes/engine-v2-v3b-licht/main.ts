import { camera, createScene, dot, shadowProbeCenter, subtract, sun } from "./scene.js";
import type { Vec3 } from "./scene.js";
import { lightingShader } from "./shaders.js";

const canvas = document.querySelector("canvas")!;
const output = document.querySelector("output")!;
const options = new URLSearchParams(location.search);
if (options.get("scale") === "0.5") {
  canvas.width /= 2;
  canvas.height /= 2;
}
const { width, height } = canvas;
const aspect = width / height;
const frameInterval = options.get("cadence") === "30" ? 1000 / 30 : 0;
const movingSun = options.get("sun") === "moving";
const sunStep = 0.05 * Math.PI / 180;
const batchFrames = 256;
const readSize = 24;
const readStride = 256;
const tolerances = { meanAbsolute: 5, p95Absolute: 10 };
const probeFrames = 32;
const stableFrames = 3;
type Mode = 0 | 1 | 2 | 3 | 4;
type Pixels = { frame: number; tick: number; millis: number; rgba: number[] };
type Observation = Omit<Pixels, "rgba"> & { meanAbsolute: number; p95Absolute: number; matches: boolean };
type Measurement = {
  seconds: number; times: number[]; batches: Promise<number[]>[];
  done: () => void; firstTick: number; lastTick: number;
};
type Probe = { remaining: number; start: number; captures: Promise<Pixels>[]; done: () => void;
  timeFirst: boolean; gpuMs?: Promise<number[]> };
type FullFrame = { pixels: string; visibleFaces?: number };
type FullProbe = { phase: number; countFaces: boolean; motionStart: boolean; resolve: (frame: Promise<FullFrame>) => void };

async function start() {
  const adapter = await navigator.gpu?.requestAdapter();
  if (!adapter || adapter.info.isFallbackAdapter) throw new Error("No hardware WebGPU adapter");
  if (!adapter.features.has("timestamp-query")) throw new Error("GPU timestamps unavailable");
  const device = await adapter.requestDevice({ requiredFeatures: ["timestamp-query"] });
  let fatal: string | undefined;
  device.addEventListener("uncapturederror", event => { fatal = event.error.message; });
  void device.lost.then(info => { fatal = `GPU device lost: ${info.message}`; });
  const { vendor, architecture, device: deviceId, description, isFallbackAdapter } = adapter.info;
  const adapterInfo = { vendor, architecture, device: deviceId, description, isFallbackAdapter, features: [...adapter.features] };
  const canvasContext = canvas.getContext("webgpu") as GPUCanvasContext | null;
  if (!canvasContext) throw new Error("No WebGPU canvas context");
  const context = canvasContext;
  const format = navigator.gpu.getPreferredCanvasFormat();
  context.configure({ device, format, alphaMode: "opaque", usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_SRC });
  const scene = createScene();

  const allocations: Record<string, number> = {};
  function buffer(label: string, size: number, usage: GPUBufferUsageFlags) {
    allocations[label] = size;
    return device.createBuffer({ label, size, usage });
  }
  function target(label: string, format: GPUTextureFormat, pixelBytes: number, targetWidth = width, targetHeight = height, copy = false) {
    allocations[label] = targetWidth * targetHeight * pixelBytes;
    return device.createTexture({ label, size: [targetWidth, targetHeight], format,
      usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING |
        (copy ? GPUTextureUsage.COPY_SRC : 0) });
  }
  const storage = GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_DST;
  const vertex = GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST;
  const uniform = buffer("frame uniforms", 128, GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST);
  const voxels = buffer("sparse occupancy", scene.words.byteLength, storage);
  const faces = buffer("face centers and normals", scene.faceData.byteLength, storage);
  const terrainMesh = buffer("static world face IDs", scene.staticMesh.byteLength, vertex);
  const bodyMesh = buffer("rotated body face IDs", scene.bodyMesh.byteLength, vertex);
  const editableMesh = buffer("editable world face ID capacity", scene.editCapacity, vertex);
  device.queue.writeBuffer(voxels, 0, scene.words);
  device.queue.writeBuffer(faces, 0, scene.faceData);
  device.queue.writeBuffer(terrainMesh, 0, scene.staticMesh);
  device.queue.writeBuffer(bodyMesh, 0, scene.bodyMesh);
  device.queue.writeBuffer(editableMesh, 0, scene.before.mesh);
  let activeMesh = scene.before.mesh;

  const initialMode = Number(options.get("mode") ?? 1);
  if (![0, 1, 2, 3, 4].includes(initialMode)) throw new Error("Invalid mode");
  let mode = initialMode as Mode;
  // Provision only the resources the timed method uses. Capture mode 0 reuses its method's page.
  const hasHistory = initialMode === 2 || initialMode === 4;
  const rejectsStale = initialMode === 4;
  const hasCache = initialMode === 3;
  const faceCount = scene.faceData.length / 8;
  const cache = hasCache ? buffer("face lighting", faceCount * 8, GPUBufferUsage.STORAGE) : undefined;
  const dirty = hasCache ? buffer("invalidated face IDs", faceCount * 4, storage) : undefined;
  const invalidated = hasHistory ? buffer("history invalidation mask", rejectsStale ? faceCount * 4 : 4, storage) : undefined;
  const positionsTexture = target("world positions and face IDs", "rgba32float", 16, width, height, true);
  const positions = positionsTexture.createView();
  const depth = target("mesh depth", "depth32float", 4).createView();
  const histories = hasHistory ? [0, 1].map(i => target(`temporal history ${i}`, "rgba32float", 16, width / 2, height / 2).createView()) : [];
  const queries = device.createQuerySet({ type: "timestamp", count: batchFrames * 2 });
  const timestamps = buffer("timestamp resolve", batchFrames * 16, GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC);
  const module = device.createShaderModule({ label: "V3b lighting", code: lightingShader(scene) });
  const errors = (await module.getCompilationInfo()).messages.filter(message => message.type === "error");
  if (errors.length) throw new Error(errors.map(message => `${message.lineNum}:${message.linePos} ${message.message}`).join("\n"));

  const vertexStage = GPUShaderStage.VERTEX, fragmentStage = GPUShaderStage.FRAGMENT, computeStage = GPUShaderStage.COMPUTE;
  const dataEntry = (binding: number, visibility: number, type: GPUBufferBindingType = "read-only-storage") =>
    ({ binding, visibility, buffer: { type } });
  const textureEntry = (binding: number) =>
    ({ binding, visibility: fragmentStage, texture: { sampleType: "unfilterable-float" as const } });
  const geometry = await device.createRenderPipelineAsync({
    layout: "auto",
    vertex: { module, entryPoint: "meshVertex", buffers: [{
      arrayStride: 4, stepMode: "instance", attributes: [{ shaderLocation: 0, offset: 0, format: "uint32" }],
    }] },
    fragment: { module, entryPoint: "meshFragment", targets: [{ format: "rgba32float" }] },
    primitive: { cullMode: "back" },
    depthStencil: { format: "depth32float", depthWriteEnabled: true, depthCompare: "less" },
  });
  const geometryGroup = device.createBindGroup({ layout: geometry.getBindGroupLayout(0), entries: [
    { binding: 0, resource: { buffer: uniform } }, { binding: 2, resource: { buffer: faces } },
  ] });
  const halfLayout = hasHistory ? device.createBindGroupLayout({ entries: [
    dataEntry(0, fragmentStage, "uniform"), dataEntry(1, fragmentStage), dataEntry(2, fragmentStage),
    textureEntry(3), textureEntry(4), dataEntry(8, fragmentStage),
  ] }) : undefined;
  const halfPipeline = halfLayout ? await device.createRenderPipelineAsync({
    layout: device.createPipelineLayout({ bindGroupLayouts: [halfLayout] }),
    vertex: { module, entryPoint: "fullScreen" },
    fragment: { module, entryPoint: "halfLight", targets: [{ format: "rgba32float" }] },
  }) : undefined;
  const halfGroups = halfLayout ? histories.map(history => device.createBindGroup({ layout: halfLayout, entries: [
    { binding: 0, resource: { buffer: uniform } }, { binding: 1, resource: { buffer: voxels } },
    { binding: 2, resource: { buffer: faces } }, { binding: 3, resource: positions }, { binding: 4, resource: history },
    { binding: 8, resource: { buffer: invalidated! } },
  ] })) : [];
  const cachePipeline = cache ? await device.createComputePipelineAsync({ layout: "auto", compute: { module, entryPoint: "updateCache" } }) : undefined;
  const cacheGroup = cachePipeline && cache && dirty ? device.createBindGroup({ layout: cachePipeline.getBindGroupLayout(0), entries: [
    { binding: 0, resource: { buffer: uniform } }, { binding: 1, resource: { buffer: voxels } },
    { binding: 2, resource: { buffer: faces } }, { binding: 5, resource: { buffer: dirty } }, { binding: 6, resource: { buffer: cache } },
  ] }) : undefined;

  // The other dynamic branches still need valid bindings. Give them a minimal unused resource.
  const unusedHistory = hasHistory ? undefined : target("unused history binding", "rgba32float", 16, 1, 1).createView();
  const unusedCache = cache ?? buffer("unused cache binding", 8, GPUBufferUsage.STORAGE);
  const finalLayout = device.createBindGroupLayout({ entries: [
    dataEntry(0, fragmentStage, "uniform"), dataEntry(1, fragmentStage), dataEntry(2, fragmentStage),
    textureEntry(3), textureEntry(4), dataEntry(7, fragmentStage),
  ] });
  const finalPipeline = await device.createRenderPipelineAsync({
    layout: device.createPipelineLayout({ bindGroupLayouts: [finalLayout] }),
    vertex: { module, entryPoint: "fullScreen" }, fragment: { module, entryPoint: "compose", targets: [{ format }] },
  });
  const finalGroups = (unusedHistory ? [unusedHistory] : histories).map(history => device.createBindGroup({
    layout: finalLayout, entries: [
      { binding: 0, resource: { buffer: uniform } }, { binding: 1, resource: { buffer: voxels } },
      { binding: 2, resource: { buffer: faces } }, { binding: 3, resource: positions },
      { binding: 4, resource: history }, { binding: 7, resource: { buffer: unusedCache } },
    ],
  }));

  const params = new ArrayBuffer(128);
  const floats = new Float32Array(params), control = new Uint32Array(params, 96, 4);
  const changes = new Uint32Array(params, 112, 4);
  floats.set([...camera.eye, 0, ...camera.right, 0, ...camera.up, 0, ...camera.forward, 0,
    ...sun, 0, width, height, camera.tangent, aspect]);
  let sunDirection = sun;
  let activeFaces = allActiveFaces();
  let pending = hasCache ? activeFaces : undefined;
  let pendingHistory: Uint32Array | undefined;
  let uploadedDirty: Uint32Array | undefined;
  let blockPresent = true;
  let phase = 0, historyIndex = 0, historyValid = false;
  let submitted = 0, completed = 0, tick = 0;
  let nextFrame = 0;
  let measurement: Measurement | undefined;
  let probe: Probe | undefined;
  let fullProbe: FullProbe | undefined;
  let sunFrame = 0;
  let lastInvalidation = pending?.length ?? 0;
  const clear = { r: 0, g: 0, b: 0, a: 0 };
  const relative = subtract(shadowProbeCenter, camera.eye);
  const probeDepth = dot(relative, camera.forward);
  const probeX = Math.round(width / 2 + height / 2 * dot(relative, camera.right) / (probeDepth * camera.tangent));
  const probeY = Math.round(height / 2 - height / 2 * dot(relative, camera.up) / (probeDepth * camera.tangent));
  const region = { x: probeX - readSize / 2, y: probeY - readSize / 2, width: readSize, height: readSize };
  if (region.x < 0 || region.y < 0 || region.x + readSize > width || region.y + readSize > height) {
    throw new Error("Shadow probe is outside the camera");
  }

  function assertGpu() {
    if (fatal) throw new Error(fatal);
  }

  function allActiveFaces() {
    const ids = new Uint32Array(scene.staticMesh.length + scene.bodyMesh.length + activeMesh.length);
    ids.set(scene.staticMesh);
    ids.set(scene.bodyMesh, scene.staticMesh.length);
    ids.set(activeMesh, scene.staticMesh.length + scene.bodyMesh.length);
    return ids;
  }

  function setBlock(present: boolean) {
    if (present === blockPresent) return;
    const updated = scene.updateBrick(present);
    device.queue.writeBuffer(voxels, scene.coarseIndex * 4, Uint32Array.of(updated.count));
    device.queue.writeBuffer(voxels, scene.directoryIndex * 4, Uint32Array.of(updated.offset));
    device.queue.writeBuffer(editableMesh, 0, updated.mesh);
    if (hasCache || rejectsStale) {
      const affected = scene.invalidatedFaces(updated.bounds, updated.mesh, activeMesh, sunDirection);
      if (hasCache) pending = pending ? Uint32Array.from(new Set([...pending, ...affected])) : affected;
      if (rejectsStale) pendingHistory = pendingHistory ? Uint32Array.from(new Set([...pendingHistory, ...affected])) : affected;
      lastInvalidation = affected.length;
    }
    activeMesh = updated.mesh;
    if (hasCache) activeFaces = allActiveFaces();
    blockPresent = present;
  }

  function setSun(direction: Vec3) {
    const magnitude = Math.hypot(...direction);
    if (!Number.isFinite(magnitude) || magnitude <= 0) throw new Error("Invalid sun direction");
    sunDirection = [direction[0] / magnitude, direction[1] / magnitude, direction[2] / magnitude];
    floats.set(sunDirection, 16);
    historyValid = false;
    if (hasCache) {
      pending = activeFaces;
      lastInvalidation = pending.length;
    }
  }

  function setMode(requested: Mode) {
    if ((requested === 2 || requested === 4) && requested !== initialMode || requested === 3 && !hasCache) {
      throw new Error("Mode was not provisioned");
    }
    if (requested !== mode) historyValid = false;
    mode = requested;
    return submitted;
  }

  function readPixels(read: GPUBuffer, frame: number, frameTick: number, start: number): Promise<Pixels> {
    return read.mapAsync(GPUMapMode.READ).then(() => {
      const millis = performance.now() - start;
      const bytes = new Uint8Array(read.getMappedRange());
      const rgba: number[] = [];
      for (let y = 0; y < readSize; y++) {
        for (let x = 0; x < readSize; x++) {
          const at = y * readStride + x * 4;
          rgba.push(bytes[at + (format === "bgra8unorm" ? 2 : 0)], bytes[at + 1],
            bytes[at + (format === "bgra8unorm" ? 0 : 2)], 255);
        }
      }
      return { frame, tick: frameTick, millis, rgba };
    }).finally(() => read.destroy());
  }

  function readTimestamps(read: GPUBuffer) {
    return read.mapAsync(GPUMapMode.READ).then(() => {
      const stamps = new BigUint64Array(read.getMappedRange());
      return Array.from({ length: stamps.length / 2 }, (_, i) => Number(stamps[i * 2 + 1] - stamps[i * 2]) / 1e6);
    }).finally(() => read.destroy());
  }

  async function readFullFrame(imageReadback: GPUBuffer, faceReadback: GPUBuffer | undefined, paddedRow: number): Promise<FullFrame> {
    try {
      await Promise.all([imageReadback.mapAsync(GPUMapMode.READ), faceReadback?.mapAsync(GPUMapMode.READ)]);
      const raw = new Uint8Array(imageReadback.getMappedRange());
      const pixels = new Uint8Array(width * height * 4);
      for (let y = 0; y < height; y++) pixels.set(raw.subarray(y * paddedRow, y * paddedRow + width * 4), y * width * 4);
      let visibleFaces: number | undefined;
      if (faceReadback) {
        const data = new Float32Array(faceReadback.getMappedRange());
        const visible = new Uint8Array(faceCount);
        for (let y = 0; y < height; y++) {
          for (let x = 0; x < width; x++) {
            const id = data[y * paddedRow + x * 4 + 3];
            if (id > 0) visible[id - 1] = 1;
          }
        }
        visibleFaces = visible.reduce((sum, value) => sum + value, 0);
      }
      return { pixels: pixels.toBase64(), visibleFaces };
    } finally {
      imageReadback.destroy();
      faceReadback?.destroy();
    }
  }

  function render(now: number) {
    if (fatal) {
      output.hidden = false;
      output.textContent = fatal;
      return;
    }
    tick++;
    if (now + 0.25 < nextFrame) {
      requestAnimationFrame(frame);
      return;
    }
    // As in V3, cap the number of frames waiting for the GPU.
    if (submitted - completed >= 2) {
      requestAnimationFrame(frame);
      return;
    }
    nextFrame = Math.max(now, nextFrame) + frameInterval;
    const sample = measurement;
    const selectedFullProbe = fullProbe && (mode !== 2 && mode !== 4 || fullProbe.phase === phase) ? fullProbe : undefined;
    if (movingSun) {
      if (selectedFullProbe?.motionStart || sample && sample.times.length === 0) sunFrame = 0;
      const angle = sunFrame++ * sunStep;
      const cosine = Math.cos(angle), sine = Math.sin(angle);
      setSun([sun[0] * cosine - sun[2] * sine, sun[1], sun[0] * sine + sun[2] * cosine]);
    }
    const dirtyCount = mode === 3 ? pending?.length ?? 0 : 0;
    if (dirtyCount && dirty && pending && pending !== uploadedDirty) {
      device.queue.writeBuffer(dirty, 0, pending);
      uploadedDirty = pending;
    }
    changes[0] = 0;
    if (mode === 4 && invalidated && pendingHistory) {
      const mask = new Uint32Array(faceCount);
      for (const id of pendingHistory) mask[id] = 1;
      device.queue.writeBuffer(invalidated, 0, mask);
      changes[0] = 1;
      pendingHistory = undefined;
    }
    control.set([mode, phase, Number(historyValid), dirtyCount]);
    device.queue.writeBuffer(uniform, 0, params);
    const encoder = device.createCommandEncoder();
    const capture = probe;
    const timedProbe = capture?.timeFirst && capture.captures.length === 0;
    const pair = sample ? (sample.times.length % batchFrames) * 2 : timedProbe ? 0 : undefined;
    const raster = encoder.beginRenderPass({
      colorAttachments: [{ view: positions, loadOp: "clear", storeOp: "store", clearValue: clear }],
      depthStencilAttachment: { view: depth, depthClearValue: 1, depthLoadOp: "clear", depthStoreOp: "discard" },
      ...(pair === undefined ? {} : { timestampWrites: { querySet: queries, beginningOfPassWriteIndex: pair } }),
    });
    raster.setPipeline(geometry);
    raster.setBindGroup(0, geometryGroup);
    raster.setVertexBuffer(0, terrainMesh);
    raster.draw(6, scene.staticMesh.length);
    raster.setVertexBuffer(0, bodyMesh);
    raster.draw(6, scene.bodyMesh.length);
    raster.setVertexBuffer(0, editableMesh);
    raster.draw(6, activeMesh.length);
    raster.end();
    if (dirtyCount && cachePipeline && cacheGroup) {
      const refresh = encoder.beginComputePass();
      refresh.setPipeline(cachePipeline);
      refresh.setBindGroup(0, cacheGroup);
      refresh.dispatchWorkgroups(Math.ceil(dirtyCount / 64));
      refresh.end();
      pending = undefined;
    }
    let finalIndex = 0;
    if ((mode === 2 || mode === 4) && halfPipeline) {
      finalIndex = 1 - historyIndex;
      const half = encoder.beginRenderPass({
        colorAttachments: [{ view: histories[finalIndex], loadOp: "clear", storeOp: "store", clearValue: clear }],
      });
      half.setPipeline(halfPipeline);
      half.setBindGroup(0, halfGroups[historyIndex]);
      half.draw(3);
      half.end();
      historyIndex = finalIndex;
      historyValid = true;
      phase = (phase + 1) % 4;
    }
    const image = context.getCurrentTexture();
    const final = encoder.beginRenderPass({
      colorAttachments: [{ view: image.createView(), loadOp: "clear", storeOp: "store", clearValue: clear }],
      ...(pair === undefined ? {} : { timestampWrites: { querySet: queries, endOfPassWriteIndex: pair + 1 } }),
    });
    final.setPipeline(finalPipeline);
    final.setBindGroup(0, finalGroups[finalIndex]);
    final.draw(3);
    final.end();
    const pixelReadback = capture ? device.createBuffer({
      label: "shadow crop readback", size: readStride * readSize, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ,
    }) : undefined;
    if (pixelReadback) encoder.copyTextureToBuffer(
      { texture: image, origin: [region.x, region.y] }, { buffer: pixelReadback, bytesPerRow: readStride }, [readSize, readSize]);

    const paddedRow = Math.ceil(width * 4 / 256) * 256;
    const fullReadback = selectedFullProbe ? device.createBuffer({
      label: "full image readback", size: paddedRow * height, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ,
    }) : undefined;
    const faceReadback = selectedFullProbe?.countFaces ? device.createBuffer({
      label: "visible face readback", size: paddedRow * 4 * height, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ,
    }) : undefined;
    if (fullReadback) encoder.copyTextureToBuffer({ texture: image }, { buffer: fullReadback, bytesPerRow: paddedRow }, [width, height]);
    if (faceReadback) encoder.copyTextureToBuffer({ texture: positionsTexture },
      { buffer: faceReadback, bytesPerRow: paddedRow * 4 }, [width, height]);

    let queryReadback: GPUBuffer | undefined;
    let queryCount = timedProbe ? 2 : 0;
    let finished = false;
    if (sample && pair !== undefined) {
      if (!sample.times.length) sample.firstTick = tick;
      sample.lastTick = tick;
      sample.times.push(now);
      finished = now - sample.times[0] >= sample.seconds * 1000;
      queryCount = pair + 2;
    }
    if (timedProbe || finished || queryCount === batchFrames * 2) {
      queryReadback = device.createBuffer({ label: "timestamp readback", size: queryCount * 8,
        usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ });
      encoder.resolveQuerySet(queries, 0, queryCount, timestamps, 0);
      encoder.copyBufferToBuffer(timestamps, 0, queryReadback, 0, queryCount * 8);
    }
    device.queue.submit([encoder.finish()]);
    const frameNumber = ++submitted;
    if (capture && pixelReadback) {
      capture.captures.push(readPixels(pixelReadback, frameNumber, tick, capture.start));
      if (--capture.remaining === 0) {
        probe = undefined;
        capture.done();
      }
    }
    if (selectedFullProbe && fullReadback) {
      fullProbe = undefined;
      selectedFullProbe.resolve(readFullFrame(fullReadback, faceReadback, paddedRow));
    }
    if (queryReadback) {
      const timings = readTimestamps(queryReadback);
      if (sample) sample.batches.push(timings);
      if (timedProbe && capture) capture.gpuMs = timings;
    }
    if (sample && finished) {
      measurement = undefined;
      sample.done();
    }
    void device.queue.onSubmittedWorkDone().then(() => { completed = Math.max(completed, frameNumber); });
    requestAnimationFrame(frame);
  }

  function frame(now: number) {
    try { render(now); }
    catch (error) {
      fatal = String(error);
      output.hidden = false;
      output.textContent = fatal;
      console.error(error);
    }
  }

  async function capture(count: number, start: number, timeFirst = false) {
    if (probe || measurement || fullProbe) throw new Error("Concurrent measurement or readback");
    let done!: () => void;
    const finished = new Promise<void>(resolve => { done = resolve; });
    const captures: Promise<Pixels>[] = [];
    const active: Probe = { remaining: count, start, captures, done, timeFirst };
    probe = active;
    await finished;
    const result = await Promise.all(captures);
    assertGpu();
    return { result, gpuMs: (await active.gpuMs)?.[0] };
  }

  function compare(pixels: Pixels, reference: number[]): Observation {
    const errors: number[] = [];
    for (let i = 0; i < pixels.rgba.length; i++) {
      if (i % 4 !== 3) errors.push(Math.abs(pixels.rgba[i] - reference[i]));
    }
    const meanAbsolute = errors.reduce((sum, error) => sum + error, 0) / errors.length;
    errors.sort((a, b) => a - b);
    const p95Absolute = errors[Math.ceil(errors.length * 0.95) - 1];
    return { frame: pixels.frame, tick: pixels.tick, millis: pixels.millis, meanAbsolute, p95Absolute,
      matches: meanAbsolute <= tolerances.meanAbsolute && p95Absolute <= tolerances.p95Absolute };
  }

  Object.assign(window, { benchmark: {
    info: { adapterInfo, width, height, format, region, tolerances, stableFrames, probeFrames, allocations,
      transientBytes: { timestampReadbackMax: batchFrames * 16, pixelReadbackEach: readStride * readSize },
      worldBricks: scene.worldBricks, bodyBricks: scene.bodyBricks, worldSize: scene.worldSize, faceCount,
      exposedFaces: activeFaces.length, camera, sun, shadowProbeCenter, sunStepDegrees: movingSun ? 0.05 : 0,
      solarHistoryReset: movingSun },
    status: () => ({ fatal, mode, tick, submitted, completed, blockPresent, hidden: document.hidden }),
    setMode, setBlock, setSun,
    async measure(seconds: number) {
      assertGpu();
      if (measurement || probe || fullProbe || seconds <= 0 || seconds > 30) throw new Error("Invalid sample or concurrent run");
      let done!: () => void;
      const finished = new Promise<void>(resolve => { done = resolve; });
      const sample = { seconds, done, times: [], batches: [], firstTick: 0, lastTick: 0 } as Measurement;
      measurement = sample;
      await finished;
      const gpuMs = (await Promise.all(sample.batches)).flat();
      assertGpu();
      return { times: sample.times, gpuMs, firstTick: sample.firstTick, lastTick: sample.lastTick, hidden: document.hidden };
    },
    async reference() { return (await capture(1, performance.now())).result[0].rgba; },
    async motionReference() {
      if (!movingSun) throw new Error("Motion reference requires a moving sun");
      sunFrame = 0;
      const { result } = await capture(probeFrames, performance.now());
      return result.map(frame => frame.rgba);
    },
    async timedReference() {
      const { result, gpuMs } = await capture(1, performance.now(), true);
      return { rgba: result[0].rgba, gpuMs, lastInvalidation };
    },
    async fullFrame(phase: number, countFaces: boolean, motionStart: boolean) {
      assertGpu();
      if (fullProbe || probe || measurement) throw new Error("Concurrent measurement or readback");
      return new Promise<FullFrame>(resolve => { fullProbe = { phase, countFaces, motionStart, resolve }; });
    },
    async inspectEdit(reference: number[][]) {
      assertGpu();
      if (reference.length !== (movingSun ? probeFrames : 1) || reference.some(frame => frame.length !== readSize ** 2 * 4)) {
        throw new Error("Unexpected reference size");
      }
      const start = performance.now(), editTick = tick, editFrame = submitted;
      if (movingSun) {
        sunDirection = sun;
        sunFrame = 0;
      }
      setBlock(!blockPresent);
      const { result: sequence, gpuMs } = await capture(probeFrames, start, true);
      const observations = sequence.map((pixels, index) => compare(pixels, reference[movingSun ? index : 0]));
      const first = observations.findIndex((_, index) =>
        observations.slice(index, index + stableFrames).length === stableFrames &&
        observations.slice(index, index + stableFrames).every(observation => observation.matches));
      const match = first === -1 ? null : {
        frames: observations[first].tick - editTick, submittedFrames: observations[first].frame - editFrame,
        millis: observations[first].millis,
      };
      return { blockPresent, lastInvalidation, gpuMs, observations, match, firstImage: sequence[0].rgba,
        finalImage: sequence[first === -1 ? sequence.length - 1 : first].rgba };
    },
  } });
  output.hidden = true;
  requestAnimationFrame(frame);
}

start().catch(error => {
  output.textContent = String(error);
  console.error(error);
  Object.assign(window, { benchmarkError: String(error) });
});
