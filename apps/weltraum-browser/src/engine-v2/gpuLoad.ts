const workload = /* wgsl */ `
override iterations: u32;
@group(0) @binding(0) var<storage, read_write> output: array<vec4u>;

@compute @workgroup_size(128) fn run(@builtin(global_invocation_id) thread: vec3u) {
  let seed = thread.x + 1u;
  var value = vec4u(seed, seed * 17u, seed * 31u, seed * 47u);
  for (var i = 0u; i < iterations; i++) {
    value = value ^ (value << vec4u(13u));
    value = value ^ (value >> vec4u(17u));
    value = value ^ (value << vec4u(5u));
    value = value * vec4u(3u, 5u, 7u, 11u) + value.yzwx;
  }
  output[thread.x] = value;
}
`;

// Measurement only. A dependent loop writes results to GPU memory. Scene cadence
// is limited by normal queue backpressure and continues to request every RAF.
export async function createGpuLoad(device: GPUDevice, iterations: number) {
  const workgroups = 2048;
  const output = device.createBuffer({ size: workgroups * 128 * 16, usage: GPUBufferUsage.STORAGE });
  const module = device.createShaderModule({ label: "Measured GPU workload", code: workload });
  const pipeline = await device.createComputePipelineAsync({
    layout: "auto", compute: { module, entryPoint: "run", constants: { iterations } },
  });
  const group = device.createBindGroup({
    layout: pipeline.getBindGroupLayout(0), entries: [{ binding: 0, resource: { buffer: output } }],
  });
  return (encoder: GPUCommandEncoder, timestampWrites?: GPUComputePassTimestampWrites) => {
    const pass = encoder.beginComputePass({ label: "Measured GPU workload", timestampWrites });
    pass.setPipeline(pipeline);
    pass.setBindGroup(0, group);
    pass.dispatchWorkgroups(workgroups);
    pass.end();
  };
}
