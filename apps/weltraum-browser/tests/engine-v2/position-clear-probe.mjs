// Browser-only A/B. Both arms allocate the same resources and inspect the same
// attachments before and after the plant pass. Only position initialization varies.
export function installPositionClearProbe(arm) {
  if (arm !== "clear" && arm !== "copy") throw Error("Unknown position clear arm");
  let device, pipeline, counters, zeroBuffer, frameUniform, geometry, pending, sequence = 0;
  const rawTextures = new WeakSet(), rawViews = new WeakMap(), sceneGroups = new WeakMap();
  const kinds = ["missingPosition", "missingNormal", "missingBoth", "classConflict", "sameClassDepthConflict", "differentClassDepthConflict"];
  const bytes = 2 * kinds.length * 4;
  const depthQuanta = 32;

  const writeBuffer = GPUQueue.prototype.writeBuffer;
  GPUQueue.prototype.writeBuffer = function (buffer, offset, data, ...rest) {
    if (offset === 0 && data instanceof Float32Array && data.length === 28 && data[16] === 1920 && data[17] === 1080) frameUniform = buffer;
    return writeBuffer.call(this, buffer, offset, data, ...rest);
  };

  const createTexture = GPUDevice.prototype.createTexture;
  GPUDevice.prototype.createTexture = function (desc) {
    if (desc.label !== "Raw surface positions") return createTexture.call(this, desc);
    if (desc.format !== "rgba32float") throw Error("Unexpected raw position format");
    const texture = createTexture.call(this, { ...desc, usage: desc.usage | GPUTextureUsage.COPY_DST });
    device = this;
    rawTextures.add(texture);
    return texture;
  };
  const createView = GPUTexture.prototype.createView;
  GPUTexture.prototype.createView = function (...args) {
    const v = createView.apply(this, args);
    if (rawTextures.has(this)) rawViews.set(v, this);
    return v;
  };

  function initialize(width, height) {
    const pitch = Math.ceil(width * 16 / 256) * 256;
    if (!zeroBuffer || zeroBuffer.size !== pitch * height) {
      zeroBuffer?.destroy();
      zeroBuffer = device.createBuffer({ label: "Position clear source", size: pitch * height,
        usage: GPUBufferUsage.COPY_SRC, mappedAtCreation: true });
      new Uint8Array(zeroBuffer.getMappedRange()).fill(0);
      zeroBuffer.unmap();
    }
    if (!pipeline) {
      counters = device.createBuffer({ size: bytes,
        usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_SRC | GPUBufferUsage.COPY_DST });
      const layout = device.createBindGroupLayout({ entries: [
        ...[0, 1].map(binding => ({ binding, visibility: GPUShaderStage.COMPUTE, texture: { sampleType: "unfilterable-float" } })),
        { binding: 2, visibility: GPUShaderStage.COMPUTE, texture: { sampleType: "depth" } },
        { binding: 3, visibility: GPUShaderStage.COMPUTE, buffer: { type: "storage" } },
        { binding: 4, visibility: GPUShaderStage.COMPUTE, buffer: { type: "uniform" } },
      ] });
      const code = `
        @group(0) @binding(0) var positions: texture_2d<f32>;
        @group(0) @binding(1) var normals: texture_2d<f32>;
        @group(0) @binding(2) var depths: texture_depth_2d;
        @group(0) @binding(3) var<storage, read_write> result: array<atomic<u32>, 12>;
        @group(0) @binding(4) var<uniform> frame: array<vec4f, 7>;
        fn record(kind: u32, reverseIndex: u32) {
          atomicAdd(&result[kind], 1u);
          atomicMax(&result[6u + kind], reverseIndex);
        }
        @compute @workgroup_size(8, 8)
        fn scan(@builtin(global_invocation_id) id: vec3u) {
          let size = textureDimensions(depths);
          if (any(id.xy >= size)) { return; }
          let pixel = vec2i(id.xy);
          let depth = textureLoad(depths, pixel, 0);
          if (depth >= 1.0) { return; }
          let p = textureLoad(positions, pixel, 0);
          let n = textureLoad(normals, pixel, 0);
          let reverseIndex = size.x * size.y - (id.y * size.x + id.x);
          let noPosition = p.w == 0.0;
          let noNormal = all(n.xyz == vec3f(0));
          if (noPosition || noNormal) {
            var kind = 0u;
            if (noNormal) { kind = select(1u, 2u, noPosition); }
            record(kind, reverseIndex);
            return;
          }
          let expected = select(select(1.0, 2.0, n.w >= 2.0), 3.0, n.w >= 8.0);
          let classConflict = p.w != expected;
          if (classConflict) { record(3u, reverseIndex); }
          let forward = frame[3].xyz;
          let z = dot(p.xyz - frame[0].xyz, forward);
          var depthConflict = z <= 0.0;
          if (z > 0.0) {
            let projected = 1.0000714 - 0.08 / z;
            // Diagnostic allowance for raster depth rounding, plus world-coordinate
            // subtraction and projection error. This never changes the rendered scene.
            let zMargin = dot(abs(p.xyz) + abs(frame[0].xyz), abs(forward)) * 0.000001;
            let tolerance = ${depthQuanta}.0 / 16777215.0 + 0.08 * zMargin / (z * z);
            depthConflict = abs(projected - depth) > tolerance;
          }
          if (depthConflict) { record(select(4u, 5u, classConflict), reverseIndex); }
        }`;
      pipeline = device.createComputePipeline({ label: "Pre-plant MRT coverage",
        layout: device.createPipelineLayout({ bindGroupLayouts: [layout] }),
        compute: { module: device.createShaderModule({ code }), entryPoint: "scan" } });
    }
    return pitch;
  }

  function bind(position, normal, depth, camera) {
    return device.createBindGroup({ layout: pipeline.getBindGroupLayout(0),
      entries: [position, normal, depth, { buffer: counters }, { buffer: camera }].map((resource, binding) => ({ binding, resource })) });
  }
  function scan(encoder, group, width, height) {
    const read = device.createBuffer({ size: bytes, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ });
    encoder.clearBuffer(counters);
    const pass = encoder.beginComputePass({ label: "Scan MRT coverage" });
    pass.setPipeline(pipeline);
    pass.setBindGroup(0, group);
    pass.dispatchWorkgroups(Math.ceil(width / 8), Math.ceil(height / 8));
    pass.end();
    encoder.copyBufferToBuffer(counters, 0, read, 0, bytes);
    return async () => {
      try {
        await read.mapAsync(GPUMapMode.READ);
        const words = new Uint32Array(read.getMappedRange());
        return Object.fromEntries(kinds.map((kind, i) => {
          const index = width * height - words[kinds.length + i];
          return [kind, { count: words[i], firstPixel: words[i] ? [index % width, Math.floor(index / width)] : null }];
        }));
      } finally { read.destroy(); }
    };
  }

  // Isolated fixture uses the same pipeline as the scene. Clear depth suppresses
  // every defect. Covered depth exercises the missing, class and depth cases.
  function controls(encoder) {
    const size = [7, 1];
    const create = (format, usage) => device.createTexture({ size, format, usage: usage | GPUTextureUsage.TEXTURE_BINDING });
    const p = create("rgba32float", GPUTextureUsage.COPY_DST), n = create("rgba16float", GPUTextureUsage.COPY_DST);
    const z = create("depth24plus", GPUTextureUsage.RENDER_ATTACHMENT);
    const validZ = 0.08 / (Math.fround(1.0000714) - 0.5);
    device.queue.writeTexture({ texture: p }, new Float32Array([
      0,0,0,0, 1,2,validZ,1, 0,0,0,0, 1,2,validZ,2, 1,2,1,1, 1,2,1,3, 1,2,validZ,1]), {}, size);
    device.queue.writeTexture({ texture: n }, new Uint16Array([
      0,0x3c00,0,0, 0,0,0,0, 0,0,0,0, 0,0x3c00,0,0x4fc0, 0,0x3c00,0,0, 0,0x3c00,0,0, 0,0x3c00,0,0]), {}, size);
    const camera = device.createBuffer({ size: 112, usage: GPUBufferUsage.UNIFORM, mappedAtCreation: true });
    new Float32Array(camera.getMappedRange())[14] = 1;
    camera.unmap();
    const depth = z.createView(), group = bind(p.createView(), n.createView(), depth, camera);
    const reads = [1, 0.5].map(depthClearValue => {
      encoder.beginRenderPass({ colorAttachments: [], depthStencilAttachment: {
        view: depth, depthLoadOp: "clear", depthClearValue, depthStoreOp: "store" } }).end();
      return scan(encoder, group, ...size);
    });
    return async () => {
      try {
        const [sky, covered] = await Promise.all(reads.map(read => read()));
        for (const [i, kind] of kinds.entries()) {
          const hit = covered[kind];
          const count = kind === "classConflict" ? 2 : 1;
          if (sky[kind].count !== 0 || hit.count !== count || hit.firstPixel?.[0] !== i || hit.firstPixel[1] !== 0) {
            throw Error("GPU position clear control failed: " + JSON.stringify({ sky, covered }));
          }
        }
        return { sky, covered };
      } finally { p.destroy(); n.destroy(); z.destroy(); camera.destroy(); }
    };
  }

  const begin = GPUCommandEncoder.prototype.beginRenderPass;
  GPUCommandEncoder.prototype.beginRenderPass = function (desc) {
    const attachments = desc.colorAttachments;
    const raw = rawViews.get(attachments[0]?.view);
    if (raw && attachments[0].loadOp === "clear") {
      if (geometry || pending) throw Error("Unclaimed position clear probe frame");
      const pitch = initialize(raw.width, raw.height);
      geometry = { raw, position: attachments[0].view, normal: attachments[1].view, depth: desc.depthStencilAttachment.view };
      if (arm === "copy") {
        this.copyBufferToTexture({ buffer: zeroBuffer, bytesPerRow: pitch }, { texture: raw }, [raw.width, raw.height]);
        desc = { ...desc, colorAttachments: [{ ...attachments[0], loadOp: "load" }, ...attachments.slice(1)] };
      }
    } else if (desc.label === "Lagoon plants") {
      if (!geometry || raw !== geometry.raw || attachments[1].view !== geometry.normal || desc.depthStencilAttachment.view !== geometry.depth) {
        throw Error("Position clear probe did not observe the geometry pass feeding the plant pass");
      }
      if (!frameUniform) throw Error("Missing scene projection uniform");
      const { width, height } = raw;
      let group = sceneGroups.get(geometry.normal);
      if (!group) {
        group = bind(geometry.position, geometry.normal, geometry.depth, frameUniform);
        sceneGroups.set(geometry.normal, group);
      }
      geometry.group = group;
      geometry.prePlant = scan(this, group, width, height);
    }
    return begin.call(this, desc);
  };
  const beginCompute = GPUCommandEncoder.prototype.beginComputePass;
  GPUCommandEncoder.prototype.beginComputePass = function (desc) {
    if (desc?.label === "Resolve surface positions") {
      if (!geometry?.prePlant) throw Error("Missing pre-plant scan at position resolve");
      const { group, prePlant, raw: { width, height } } = geometry;
      const postPlant = scan(this, group, width, height);
      const control = sequence === 0 ? controls(this) : undefined;
      const frame = ++sequence;
      pending = async () => {
        const [before, after, positiveControl] = await Promise.all([prePlant(), postPlant(), control?.()]);
        return { arm, frame, width, height, depthQuanta, prePlant: before, postPlant: after, positiveControl };
      };
      geometry = undefined;
    }
    return beginCompute.call(this, desc);
  };
  return {
    readFrame() {
      if (!pending) throw Error("Missing pre-plant position clear readback");
      const read = pending;
      pending = undefined;
      return read();
    },
  };
}
