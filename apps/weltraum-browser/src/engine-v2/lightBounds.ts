import { Box3 } from "three";

/** Preorder BVH. Each record is [min.xyz, escape, max.xyz, item] (32 bytes). */
export function packLightBounds(boxes: readonly Box3[]): Float32Array<ArrayBuffer> {
  const data = new Float32Array(Math.max(0, 2 * boxes.length - 1) * 8);
  if (!boxes.length) return data;
  const indices = new Uint32Array(data.buffer);
  const items = boxes.map((_, index) => index);
  const bounds = new Box3();
  let next = 0;

  function append(first: number, last: number) {
    const node = next++;
    bounds.copy(boxes[items[first]]);
    for (let index = first + 1; index < last; index++) bounds.union(boxes[items[index]]);
    bounds.min.toArray(data, node * 8);
    bounds.max.toArray(data, node * 8 + 4);
    if (last - first === 1) {
      indices[node * 8 + 7] = items[first];
    } else {
      const x = bounds.max.x - bounds.min.x;
      const y = bounds.max.y - bounds.min.y;
      const z = bounds.max.z - bounds.min.z;
      const axis = x >= y && x >= z ? "x" : y >= z ? "y" : "z";
      const sorted = items.slice(first, last).sort((a, b) =>
        boxes[a].min[axis] + boxes[a].max[axis] - boxes[b].min[axis] - boxes[b].max[axis]);
      for (const [offset, item] of sorted.entries()) items[first + offset] = item;
      indices[node * 8 + 7] = 0xffffffff;
      const mid = first + Math.floor((last - first) / 2);
      append(first, mid);
      append(mid, last);
    }
    indices[node * 8 + 3] = next;
  }

  append(0, items.length);
  return data;
}
