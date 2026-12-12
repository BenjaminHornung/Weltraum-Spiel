import { Box3, Matrix4, Quaternion, Vector3 } from "three";
import { blockBytes, type Cell } from "./protocol";
import type { TerrainBlock } from "./terrain";
import { packLightBounds } from "./lightBounds";

// This layout matches the three-level terrain lookup in the V3b shader.
export const terrainBricks = [32, 8, 32] as const;
const terrainCoarse = terrainBricks.map(size => size / 4);
export const coarseCount = terrainCoarse.reduce((count, size) => count * size, 1);
export const brickCount = terrainBricks.reduce((count, size) => count * size, 1);

export interface VoxelBody {
  localBounds: Box3;
  bounds: Box3;
  pose: Float32Array<ArrayBuffer>;
  bits: Uint32Array<ArrayBuffer>;
  size: Cell;
  bitOffset: number;
}

const position = new Vector3(), rotation = new Quaternion(), transform = new Matrix4();
const unitScale = new Vector3(1, 1, 1);

// Each 16³ brick already reserves one GPU word. Mark its 8 × 2 × 8
// subregions, so rays can jump across empty space just above the ground.
export function lightBrickMask(bits: Uint8Array): number {
  let mask = 0;
  for (let z = 0; z < 16; z++) {
    for (let pair = 0; pair < 8; pair++) {
      const start = z * 32 + pair * 4;
      const shift = (z >> 3) * 16 + pair * 2;
      if (bits[start] | bits[start + 2]) mask |= 1 << shift;
      if (bits[start + 1] | bits[start + 3]) mask |= 2 << shift;
    }
  }
  return mask >>> 0;
}

export function updateCasterPose(body: Pick<VoxelBody, "localBounds" | "bounds" | "pose">,
  values: Float32Array, dirty: Box3[]): boolean {
  const { pose } = body;
  if (values.every((value, axis) => value === pose[axis < 3 ? axis : axis + 1])) return false;
  position.fromArray(values);
  rotation.fromArray(values, 3);
  const previous = body.bounds;
  body.bounds = body.localBounds.clone().applyMatrix4(transform.compose(position, rotation, unitScale));
  dirty.push(previous, body.bounds);
  pose.set(values.subarray(0, 3));
  pose.set(values.subarray(3), 4);
  return true;
}

function address(x: number, y: number, z: number, size: readonly number[]) {
  return x + size[0] * (y + size[1] * z);
}

export function createVoxelLighting(device: GPUDevice) {
  const storage = GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_DST;
  const terrain = device.createBuffer({ size: (coarseCount + brickCount) * 4 + brickCount * blockBytes, usage: storage });
  const masks = new Uint32Array(brickCount);
  const coarse = new Uint32Array(coarseCount);
  let coarseDirty = false;
  let descriptors = device.createBuffer({ size: 64, usage: storage });
  let voxels = device.createBuffer({ size: 4, usage: storage });
  let invalidation = device.createBuffer({ size: 32, usage: storage });
  let boundsTree = device.createBuffer({ size: 32, usage: storage });
  let revision = 0;

  function reserve(buffer: GPUBuffer, size: number) {
    if (size <= buffer.size) return buffer;
    const capacity = Math.max(size, buffer.size * 2);
    buffer.destroy();
    revision++;
    return device.createBuffer({ size: capacity, usage: storage });
  }

  function updateBlock({ coordinates: [x, y, z], bits }: TerrainBlock) {
    if (x < 0 || x >= terrainBricks[0] || y < 0 || y >= terrainBricks[1] || z < 0 || z >= terrainBricks[2]) return;
    const brick = address(x, y, z, terrainBricks);
    const mask = bits ? lightBrickMask(bits) : 0;
    if (masks[brick] !== mask) {
      if (!mask || !masks[brick]) {
        coarse[address(x >> 2, y >> 2, z >> 2, terrainCoarse)] += mask ? 1 : -1;
        coarseDirty = true;
      }
      masks[brick] = mask;
      device.queue.writeBuffer(terrain, (coarseCount + brick) * 4, masks, brick, 1);
    }
    if (bits) device.queue.writeBuffer(terrain, (coarseCount + brickCount) * 4 + brick * blockBytes, bits.slice());
  }

  function upload(bodies: readonly VoxelBody[], membershipChanged: boolean, posesChanged: boolean, dirty: Box3[]) {
    if (coarseDirty) {
      device.queue.writeBuffer(terrain, 0, coarse);
      coarseDirty = false;
    }
    if (membershipChanged) {
      let wordCount = 0;
      for (const body of bodies) {
        body.bitOffset = wordCount;
        wordCount += body.bits.length;
      }
      if (wordCount) {
        voxels = reserve(voxels, wordCount * 4);
        const bits = new Uint32Array(wordCount);
        for (const body of bodies) bits.set(body.bits, body.bitOffset);
        device.queue.writeBuffer(voxels, 0, bits);
      }
    }
    if (bodies.length && (membershipChanged || posesChanged)) {
      const bounds = packLightBounds(bodies.map(body => body.bounds));
      boundsTree = reserve(boundsTree, bounds.byteLength);
      device.queue.writeBuffer(boundsTree, 0, bounds);
      // Four vec4s per body. Grid dimensions and the word offset share integer lanes.
      const bodyData = new Float32Array(bodies.length * 16);
      const integers = new Uint32Array(bodyData.buffer);
      let offset = 0;
      for (const body of bodies) {
        bodyData.set(body.pose, offset);
        bodyData.set(body.localBounds.min.toArray(), offset + 8);
        integers.set([...body.size, body.bitOffset], offset + 12);
        offset += 16;
      }
      descriptors = reserve(descriptors, bodyData.byteLength);
      device.queue.writeBuffer(descriptors, 0, bodyData);
    }
    if (dirty.length) {
      const bounds = packLightBounds(dirty);
      invalidation = reserve(invalidation, bounds.byteLength);
      device.queue.writeBuffer(invalidation, 0, bounds);
    }
    return revision;
  }

  return {
    updateBlock,
    upload,
    bindings: () => [
      { binding: 4, resource: { buffer: terrain } },
      { binding: 5, resource: { buffer: descriptors } },
      { binding: 6, resource: { buffer: voxels } },
      { binding: 7, resource: { buffer: invalidation } },
      { binding: 10, resource: { buffer: boundsTree } },
    ],
  };
}
