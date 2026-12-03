import { coreColors } from "./particles";
import { cellMeters, type Changes } from "./protocol";

type FlightSnapshot = Pick<Changes, "particlePositions" | "particleCellCounts" | "particleMaterialIds" | "particlePaletteIds">;

const wordsPerPacket = 5;
export const flightVoxelBuffers: GPUVertexBufferLayout[] = [{
  arrayStride: wordsPerPacket * 4, stepMode: "instance",
  attributes: [
    { shaderLocation: 0, offset: 0, format: "float32x4" },
    { shaderLocation: 1, offset: 16, format: "float32" },
  ],
}];

export const coreFlightPaletteWGSL = `
fn sceneColor(owner: f32, fallback: vec3f) -> vec3f {
  switch i32(-owner) {
    ${coreColors.map((hex, id) => {
      if (!hex) return "";
      const rgb = [1, 3, 5].map(start => (parseInt(hex.slice(start, start + 2), 16) / 255).toFixed(8));
      return `case ${id}: { return vec3f(${rgb.join(", ")}); }`;
    }).join("\n")}
    default: { return fallback; }
  }
}`;

export function createFlightVoxels(device: GPUDevice) {
  let data = new Float32Array(0);
  let buffer: GPUBuffer | undefined;
  let count = 0;

  function update({ particlePositions, particleCellCounts, particleMaterialIds, particlePaletteIds }: FlightSnapshot) {
    const nextCount = particleCellCounts.length;
    const needed = nextCount * wordsPerPacket;
    let changed = nextCount !== count;
    if (needed > data.length) {
      data = new Float32Array(Math.max(needed, data.length * 2));
      const replacement = device.createBuffer({ size: data.byteLength,
        usage: GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST, label: "Flight voxels" });
      buffer?.destroy();
      buffer = replacement;
    }
    for (let index = 0; index < nextCount; index++) {
      const slot = index * wordsPerPacket;
      const at = index * 3;
      const x = particlePositions[at], y = particlePositions[at + 1], z = particlePositions[at + 2];
      const size = Math.fround(Math.cbrt(particleCellCounts[index]) * cellMeters);
      const material = (particlePaletteIds ?? particleMaterialIds)[index];
      if (data[slot] !== x || data[slot + 1] !== y || data[slot + 2] !== z
        || data[slot + 3] !== size || data[slot + 4] !== material) {
        data[slot] = x;
        data[slot + 1] = y;
        data[slot + 2] = z;
        data[slot + 3] = size;
        data[slot + 4] = material;
        changed = true;
      }
    }
    count = nextCount;
    if (changed && buffer && count) device.queue.writeBuffer(buffer, 0, data, 0, needed);
    return changed;
  }

  function draw(pass: GPURenderPassEncoder) {
    if (!buffer || count === 0) return;
    pass.setVertexBuffer(0, buffer);
    pass.draw(36, count);
  }

  return {
    update, draw,
    get visible() { return count > 0; },
    dispose() {
      buffer?.destroy();
      buffer = undefined;
      data = new Float32Array(0);
      count = 0;
    },
  };
}
