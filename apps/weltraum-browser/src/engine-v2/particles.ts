import { Vector3 } from "three";
import { srgbColorWGSL } from "./colorSpace";
import { cellMeters, type Changes } from "./protocol";
import type { View } from "./renderer";

interface Particle {
  position: Vector3;
  velocity: Vector3;
  size: number;
  step: number;
}

const particleShader = `
struct ParticleVertex {
  @builtin(position) position: vec4f,
  @location(0) @interpolate(flat) alpha: f32,
}

@vertex fn particleVertex(@builtin(vertex_index) vertex: u32,
    @location(0) rect: vec4f, @location(1) alpha: f32) -> ParticleVertex {
  let corner = vec2f(f32(vertex & 1u), f32(vertex >> 1u)) * 2.0 - vec2f(1.0);
  return ParticleVertex(vec4f(rect.xy + corner * rect.zw, 0.0, 1.0), alpha);
}

@fragment fn particleFragment(input: ParticleVertex) -> @location(0) vec4f {
  return vec4f(${srgbColorWGSL(0xb7 / 255, 0x84 / 255, 0x55 / 255)}, input.alpha);
}
`;

export function createParticles(device: GPUDevice) {
  const module = device.createShaderModule({ label: "Debris particles", code: particleShader });
  const floatsPerInstance = 5;
  const pipeline = device.createRenderPipeline({
    label: "Debris particles",
    layout: "auto",
    vertex: { module, entryPoint: "particleVertex", buffers: [{
      arrayStride: floatsPerInstance * Float32Array.BYTES_PER_ELEMENT,
      stepMode: "instance",
      attributes: [
        { shaderLocation: 0, offset: 0, format: "float32x4" },
        { shaderLocation: 1, offset: 16, format: "float32" },
      ],
    }] },
    fragment: { module, entryPoint: "particleFragment", targets: [{ format: "rgba16float", blend: {
      color: { srcFactor: "src-alpha", dstFactor: "one-minus-src-alpha", operation: "add" },
      alpha: { srcFactor: "one", dstFactor: "one-minus-src-alpha", operation: "add" },
    } }] },
    primitive: { topology: "triangle-strip" },
  });
  const particles: Particle[] = [];
  const lifetimeSteps = 36;
  const point = new Vector3();
  let instances = new Float32Array(0);
  let buffer: GPUBuffer | undefined;

  function add({ particlePositions, particleVelocities, particleCellCounts }:
      Pick<Changes, "particlePositions" | "particleVelocities" | "particleCellCounts">, step: number) {
    for (const [index, cells] of particleCellCounts.entries()) {
      particles.push({
        position: new Vector3().fromArray(particlePositions, index * 3),
        velocity: new Vector3().fromArray(particleVelocities, index * 3),
        size: Math.cbrt(cells) * cellMeters, step,
      });
    }
  }

  function draw(pass: GPURenderPassEncoder, view: View, step: number, width: number, height: number) {
    if (!particles.length) return;
    const needed = particles.length * floatsPerInstance;
    if (needed > instances.length) {
      instances = new Float32Array(Math.max(needed, instances.length * 2));
    }
    const inverseAspect = height / width;
    let remaining = 0, written = 0;
    for (const particle of particles) {
      const age = step - particle.step;
      if (age >= lifetimeSteps) continue;
      particles[remaining++] = particle;
      const seconds = age / 60;
      point.copy(particle.position).addScaledVector(particle.velocity, seconds).sub(view.eye);
      point.y -= 4.905 * seconds * seconds;
      const depth = point.dot(view.forward);
      if (depth <= 0.08) continue;
      const scale = 1 / (view.tangent * depth);
      const halfHeight = particle.size * scale / 2;
      instances[written++] = point.dot(view.right) * scale * inverseAspect;
      instances[written++] = point.dot(view.up) * scale;
      instances[written++] = halfHeight * inverseAspect;
      instances[written++] = halfHeight;
      instances[written++] = 1 - age / lifetimeSteps;
    }
    particles.length = remaining;
    if (!written) return;
    if (!buffer || buffer.size < written * Float32Array.BYTES_PER_ELEMENT) {
      buffer?.destroy();
      buffer = device.createBuffer({ label: "Debris particle instances", size: instances.byteLength,
        usage: GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST });
    }
    device.queue.writeBuffer(buffer, 0, instances, 0, written);
    pass.setPipeline(pipeline);
    pass.setVertexBuffer(0, buffer);
    pass.draw(4, written / floatsPerInstance);
  }
  return { add, draw };
}
