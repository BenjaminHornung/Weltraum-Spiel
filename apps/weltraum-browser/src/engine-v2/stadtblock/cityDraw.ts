import stack from "../city/container-stack.json" with { type: "json" };
import { bodyMesh } from "../terrain";
import { updateCasterPose, type VoxelBody } from "../voxelLighting";
import type { Box3 } from "three";
import type { CityMesh } from "./stadtblock";

export const exhibitOrigin = stack.cityPlacement.originCells.map(v=>v*stack.cellMeters);

export interface CityScene { city: CityMesh; toyCells: Uint8Array[]; toyMaterials: Uint8Array[] }

export function createCityDraw(device: GPUDevice, bindObject: (buffer: GPUBuffer) => GPUBindGroup, scene: CityScene) {
  const resources: GPUBuffer[] = [];
  function batch(faces: Float32Array<ArrayBuffer>, materialId: number) {
    const vertex = device.createBuffer({ size: faces.byteLength, usage: GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST });
    resources.push(vertex);
    const object = device.createBuffer({ size: 32, usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST });
    resources.push(object);
    device.queue.writeBuffer(vertex, 0, faces);
    device.queue.writeBuffer(object, 0, new Float32Array([0,0,0,-materialId,0,0,0,1]));
    return { vertex, object, group: bindObject(object), count: faces.length / 6 };
  }
  try {
    const batches = scene.city.batches.map(m => batch(m.faces, m.materialId));
    const casters: VoxelBody[] = [];
    const toys = scene.toyCells.map((cells,index) => {
      if (!cells.length || cells.length % 3) throw new Error("Invalid core toy cells");
      const materials=scene.toyMaterials[index], id=materials[0];
      if (materials.length!==cells.length/3 || !materials.every(v=>v===id) || !stack.materials.some(m=>m.id===id)) {
        throw new Error("Invalid P03 container material");
      }
      const {faces,bounds,bits,size} = bodyMesh(Int32Array.from(cells));
      casters.push({ localBounds:bounds, bounds:bounds.clone(), bits, size, bitOffset:0,
        pose:new Float32Array([0,0,0,-id,0,0,0,1]) });
      return batch(faces,id);
    });
    batches.push(...toys);
    return {
      casters,
      updateToyPose(index: number, pose: Float32Array, dirty: Box3[]) {
        if (!toys[index] || pose.length !== 7 || !pose.every(Number.isFinite)) throw new Error("Invalid core toy pose");
        const placed = pose.slice();
        for (let axis = 0; axis < 3; axis++) placed[axis] += exhibitOrigin[axis];
        if (!updateCasterPose(casters[index],placed,dirty)) return false;
        device.queue.writeBuffer(toys[index].object, 0, casters[index].pose);
        return true;
      },
      /** Called with the common geometry pipeline and frame bind group already set. */
      draw(pass: GPURenderPassEncoder) {
        for (const item of batches) {
          pass.setBindGroup(1, item.group);
          pass.setVertexBuffer(0, item.vertex);
          pass.draw(6, item.count);
        }
      },
      dispose() { for (const resource of resources) resource.destroy(); },
    };
  } catch (error) {
    for (const resource of resources) resource.destroy();
    throw error;
  }
}
