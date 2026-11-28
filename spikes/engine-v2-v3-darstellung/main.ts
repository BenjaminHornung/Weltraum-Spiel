import { createScene, eye, meshTiles, pitch, sight, spansPerColumn } from "./scene.js";
import { compositeShader, geometryShader } from "./shaders.js";

const canvas = document.querySelector("canvas")!;
const output = document.querySelector("output")!;
const width = canvas.width, height = canvas.height;
const search = new URLSearchParams(location.search);
const variant = search.get("variant") ?? "A";
const light = Number(search.get("light") ?? 0);
if (!["A", "B"].includes(variant) || ![0, 1, 2].includes(light)) throw new Error("Invalid benchmark case");

async function start() {
  const adapter = await navigator.gpu?.requestAdapter();
  if (!adapter || adapter.info.isFallbackAdapter) throw new Error("No hardware WebGPU adapter");
  if (!adapter.features.has("timestamp-query")) throw new Error("GPU timestamps unavailable");
  const device = await adapter.requestDevice({ requiredFeatures: ["timestamp-query"] });
  let fatal: string | undefined;
  device.addEventListener("uncapturederror", event => { fatal = event.error.message; });
  void device.lost.then(info => { fatal = `GPU device lost: ${info.message}`; });
  const adapterInfo = {
    vendor: adapter.info.vendor, architecture: adapter.info.architecture, device: adapter.info.device,
    description: adapter.info.description, isFallbackAdapter: adapter.info.isFallbackAdapter,
  };
  const context = canvas.getContext("webgpu")!;
  const format = navigator.gpu.getPreferredCanvasFormat();
  context.configure({ device, format, alphaMode: "opaque",
    usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_SRC });

  const scene = createScene();
  const allocations: Record<string, number> = {};
  function buffer(label: string, size: number, usage: GPUBufferUsageFlags) {
    allocations[label] = size;
    return device.createBuffer({ label, size, usage });
  }
  function texture(label: string, format: GPUTextureFormat, copy = false) {
    allocations[label] = width * height * 4;
    return device.createTexture({
      label, size: [width, height], format,
      usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING |
        (copy ? GPUTextureUsage.COPY_SRC : 0),
    });
  }
  const vertices = GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST;
  const storage = GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_DST;
  const columnBuffer = buffer("voxel columns", scene.words.byteLength, storage);
  const tileBuffer = buffer("tile index", scene.headers.byteLength, storage);
  device.queue.writeBuffer(columnBuffer, 0, scene.words);
  device.queue.writeBuffer(tileBuffer, 0, scene.headers);
  const uniform = buffer("frame uniforms", 96, GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST);
  const color = texture("surface color", "rgba8unorm").createView();
  const distanceTexture = texture("distance", "r32float", true);
  const distance = distanceTexture.createView();
  const depth = variant === "A" ? texture("mesh depth", "depth32float").createView() : undefined;
  const queries = device.createQuerySet({ type: "timestamp", count: 1024 });
  const resolve = buffer("timestamp resolve", 8192, GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC);
  const readback = buffer("timestamp readback", 8192, GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST);

  const params = new ArrayBuffer(96);
  const floats = new Float32Array(params);
  const uint = new Uint32Array(params);
  const forward = [0, Math.sin(pitch), Math.cos(pitch)];
  const up = [0, Math.cos(pitch), -Math.sin(pitch)];
  const tangent = Math.tan(52 * Math.PI / 360);
  floats.set([...eye, 0, 1, 0, 0, 0, ...up, 0, ...forward, 0, width, height, tangent, width / height]);
  uint[20] = light;

  const tile = scene.editTile;
  let globalMesh: GPUBuffer | undefined;
  let localMesh: GPUBuffer | undefined;
  let globalFaces = 0, localFaces = 0;
  if (variant === "A") {
    const staticFaces = meshTiles(scene, scene.tiles.filter(other => other !== tile));
    globalFaces = staticFaces.length / 6;
    globalMesh = buffer("static exposed mesh", staticFaces.byteLength, vertices);
    device.queue.writeBuffer(globalMesh, 0, staticFaces);
    const original = meshTiles(scene, [tile]);
    scene.edit(true);
    const modified = meshTiles(scene, [tile]);
    scene.edit(false);
    localMesh = buffer("editable tile mesh capacity", Math.max(original.byteLength, modified.byteLength), vertices);
    localFaces = original.length / 6;
    device.queue.writeBuffer(localMesh, 0, original);
  }

  const geometry = device.createShaderModule({ code: geometryShader });
  const composite = device.createShaderModule({ code: compositeShader });
  for (const shader of [geometry, composite]) {
    const errors = (await shader.getCompilationInfo()).messages.filter(message => message.type === "error");
    if (errors.length) throw new Error(errors.map(message => `${message.lineNum}:${message.linePos} ${message.message}`).join("\n"));
  }
  const geometryLayout = device.createBindGroupLayout({ entries: [
    { binding: 0, visibility: GPUShaderStage.VERTEX | GPUShaderStage.FRAGMENT, buffer: { type: "uniform" } },
    { binding: 1, visibility: GPUShaderStage.FRAGMENT, buffer: { type: "read-only-storage" } },
    { binding: 2, visibility: GPUShaderStage.FRAGMENT, buffer: { type: "read-only-storage" } },
  ] });
  const pipeline = await device.createRenderPipelineAsync({
    layout: device.createPipelineLayout({ bindGroupLayouts: [geometryLayout] }),
    vertex: globalMesh ? { module: geometry, entryPoint: "meshVertex", buffers: [{
      arrayStride: 24, stepMode: "instance",
      attributes: [{ shaderLocation: 0, format: "float32x3", offset: 0 },
        { shaderLocation: 1, format: "float32x3", offset: 12 }],
    }] } : { module: geometry, entryPoint: "fullScreen" },
    fragment: { module: geometry, entryPoint: globalMesh ? "meshFragment" : "rayFragment",
      targets: [{ format: "rgba8unorm" }, { format: "r32float" }] },
    ...(depth ? { depthStencil: { format: "depth32float", depthWriteEnabled: true, depthCompare: "less" } } : {}),
  });
  const projectionPipeline = await device.createRenderPipelineAsync({
    layout: "auto",
    vertex: { module: composite, entryPoint: "fullScreen" },
    fragment: { module: composite, entryPoint: "compose", targets: [{ format }] },
  });
  const geometryGroup = device.createBindGroup({ layout: geometryLayout, entries: [
    { binding: 0, resource: { buffer: uniform } },
    { binding: 1, resource: { buffer: tileBuffer } },
    { binding: 2, resource: { buffer: columnBuffer } },
  ] });
  const projectionGroup = device.createBindGroup({ layout: projectionPipeline.getBindGroupLayout(0), entries: [
    { binding: 0, resource: { buffer: uniform } }, { binding: 1, resource: color }, { binding: 2, resource: distance },
  ] });

  let serial = 0;
  let tick = 0;
  let revision = 0;
  let marker = false;
  let lastFrame = 0;
  let sample: { count: number; times: number[]; done: () => void } | undefined;
  type Probe = { frame: number; tick: number; time: number; rgb: number[] };
  let pixelProbe: { resolve: (value: Probe) => void; reject: (error: unknown) => void } | undefined;
  let submitted = 0;
  let completed = 0;
  const transparent = { r: 0, g: 0, b: 0, a: 0 };
  const refreshSamples: number[] = [];

  function assertGpu() {
    if (fatal) throw new Error(fatal);
  }
  function render(now: number) {
    if (fatal) {
      output.textContent = fatal;
      return;
    }
    if (lastFrame) {
      refreshSamples.push(now - lastFrame);
      if (refreshSamples.length > 100) refreshSamples.shift();
    }
    lastFrame = now;
    tick++;
    // Keep overload from accumulating an unbounded GPU queue.
    if (submitted - completed >= 2) {
      requestAnimationFrame(render);
      return;
    }
    serial++;
    uint[21] = serial;
    uint[22] = revision;
    uint[23] = Number(marker);
    device.queue.writeBuffer(uniform, 0, params);
    const encoder = device.createCommandEncoder();
    const pair = sample ? sample.times.length * 2 : undefined;
    const geometryPass = encoder.beginRenderPass({
      colorAttachments: [color, distance].map(view => ({
        view, clearValue: transparent, loadOp: "clear", storeOp: "store",
      })),
      ...(depth ? { depthStencilAttachment: {
        view: depth, depthClearValue: 1, depthLoadOp: "clear", depthStoreOp: "discard",
      } } : {}),
      ...(pair === undefined ? {} : { timestampWrites: { querySet: queries, beginningOfPassWriteIndex: pair } }),
    });
    geometryPass.setPipeline(pipeline);
    geometryPass.setBindGroup(0, geometryGroup);
    if (globalMesh && localMesh) {
      geometryPass.setVertexBuffer(0, globalMesh);
      geometryPass.draw(6, globalFaces);
      geometryPass.setVertexBuffer(0, localMesh);
      geometryPass.draw(6, localFaces);
    } else {
      geometryPass.draw(3);
    }
    geometryPass.end();
    const image = context.getCurrentTexture();
    const projection = encoder.beginRenderPass({
      colorAttachments: [{ view: image.createView(), loadOp: "clear", storeOp: "store",
        clearValue: transparent }],
      ...(pair === undefined ? {} : { timestampWrites: { querySet: queries, endOfPassWriteIndex: pair + 1 } }),
    });
    projection.setPipeline(projectionPipeline);
    projection.setBindGroup(0, projectionGroup);
    projection.draw(3);
    projection.end();
    const probe = pixelProbe;
    pixelProbe = undefined;
    const pixelReadback = probe ? device.createBuffer({ size: 4, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ }) : undefined;
    if (pixelReadback) {
      encoder.copyTextureToBuffer({ texture: image, origin: editPixel }, { buffer: pixelReadback }, [1, 1]);
    }
    if (sample) {
      sample.times.push(now);
      if (sample.times.length === sample.count) {
        encoder.resolveQuerySet(queries, 0, 2 * sample.count, resolve, 0);
        encoder.copyBufferToBuffer(resolve, 0, readback, 0, sample.count * 16);
      }
    }
    device.queue.submit([encoder.finish()]);
    if (probe && pixelReadback) {
      const frame = serial, frameTick = tick;
      void pixelReadback.mapAsync(GPUMapMode.READ).then(() => {
        const time = performance.timeOrigin + performance.now();
        const [a, b, c] = new Uint8Array(pixelReadback.getMappedRange());
        probe.resolve({ frame, tick: frameTick, time, rgb: format === "bgra8unorm" ? [c, b, a] : [a, b, c] });
      }, probe.reject).finally(() => pixelReadback.destroy());
    }
    const current = ++submitted;
    void device.queue.onSubmittedWorkDone().then(() => { completed = Math.max(completed, current); });
    if (sample && sample.times.length === sample.count) {
      const done = sample.done;
      sample = undefined;
      done();
    }
    requestAnimationFrame(render);
  }

  function toggleBlock() {
    assertGpu();
    if (revision >= 254) throw new Error("Edit revision exceeds marker range");
    const time = performance.timeOrigin + performance.now();
    const firstTick = tick + 1;
    revision++;
    scene.edit(revision % 2 === 1);
    const data = scene.words.subarray(tile.offset, tile.offset + tile.side ** 2 * spansPerColumn);
    device.queue.writeBuffer(columnBuffer, tile.offset * 4, data);
    if (localMesh) {
      const newFaces = meshTiles(scene, [tile]);
      device.queue.writeBuffer(localMesh, 0, newFaces);
      localFaces = newFaces.length / 6;
    }
    return { revision, time, firstFrame: serial + 1, firstTick };
  }

  const editVector = scene.editCenter.map((value, index) => value - eye[index]);
  const cameraZ = editVector[1] * forward[1] + editVector[2] * forward[2];
  const cameraY = editVector[1] * up[1] + editVector[2] * up[2];
  const editPixel = [
    Math.round(width / 2 + editVector[0] / (cameraZ * tangent) * height / 2),
    Math.round(height / 2 - cameraY / (cameraZ * tangent) * height / 2),
  ];
  if (editPixel.some((value, axis) => value < 5 || value >= [width, height][axis] - 5)) {
    throw new Error(`Edit not visible: ${editPixel}`);
  }

  Object.assign(window, { benchmark: {
    info: { adapterInfo, variant, light, width, height, format, allocations, plants: scene.planted, sight,
      meshFaces: globalFaces + localFaces, editPixel, voxelBytes: scene.words.byteLength + scene.headers.byteLength,
      timeOrigin: performance.timeOrigin },
    status: () => ({ fatal, serial, revision, submitted, completed, refreshSamples: [...refreshSamples],
      hidden: document.hidden }),
    async measure(count: number) {
      assertGpu();
      if (sample || count < 2 || count > 512) throw new Error("Invalid sample or concurrent run");
      let done!: () => void;
      const finished = new Promise<void>(resolve => { done = resolve; });
      const times: number[] = [];
      sample = { count, times, done };
      await finished;
      assertGpu();
      await readback.mapAsync(GPUMapMode.READ, 0, count * 16);
      const stamp = new BigUint64Array(readback.getMappedRange(0, count * 16));
      const gpuMs = Array.from({ length: count }, (_, index) => Number(stamp[index * 2 + 1] - stamp[index * 2]) / 1e6);
      readback.unmap();
      assertGpu();
      return { times, gpuMs, hidden: document.hidden };
    },
    enableMarker() { marker = true; },
    async inspectDistance() {
      assertGpu();
      const read = device.createBuffer({ size: width * height * 4, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ });
      try {
        const encoder = device.createCommandEncoder();
        encoder.copyTextureToBuffer({ texture: distanceTexture }, { buffer: read, bytesPerRow: width * 4 }, [width, height]);
        device.queue.submit([encoder.finish()]);
        await read.mapAsync(GPUMapMode.READ);
        const bins = [32, 128, 256, 512, 900, 990].map(metres => ({ metres, pixels: 0 }));
        let maximum = 0;
        let terrainPixels = 0;
        for (const metres of new Float32Array(read.getMappedRange())) {
          if (metres <= 0) continue;
          terrainPixels++;
          maximum = Math.max(maximum, metres);
          for (const bin of bins) if (metres >= bin.metres) bin.pixels++;
        }
        return { maximum, terrainPixels, bins };
      } finally { read.destroy(); }
    },
    async inspectEdit(change: boolean) {
      assertGpu();
      if (pixelProbe) throw new Error("Pixel probe is already pending");
      const edit = change ? toggleBlock() : null;
      const pixel = await new Promise<Probe>((resolve, reject) => { pixelProbe = { resolve, reject }; });
      return { edit, pixel };
    },
    getRevision: () => revision,
    toggleBlock,
  } });
  output.hidden = true;
  requestAnimationFrame(render);
}

start().catch(error => {
  output.textContent = String(error);
  console.error(error);
  Object.assign(window, { benchmarkError: String(error) });
});
