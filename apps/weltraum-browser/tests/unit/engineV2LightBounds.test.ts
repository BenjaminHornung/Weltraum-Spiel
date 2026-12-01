import { Box3, Ray, Vector3 } from "three";
import { expect, test } from "vitest";
import { packLightBounds } from "../../src/engine-v2/lightBounds";
import { updateCasterPose } from "../../src/engine-v2/voxelLighting";

function candidateBoxes(boxes: readonly Box3[], ray: Ray) {
  const packed = packLightBounds(boxes);
  const words = new Uint32Array(packed.buffer);
  const candidates: number[] = [];
  const nodeBounds = new Box3();
  const end = words[3];
  expect(end * 8).toBe(packed.length);
  for (let node = 0; node < end;) {
    const offset = node * 8;
    nodeBounds.min.fromArray(packed, offset);
    nodeBounds.max.fromArray(packed, offset + 4);
    if (!ray.intersectsBox(nodeBounds)) {
      const escape = words[offset + 3];
      expect(escape).toBeGreaterThan(node);
      node = escape;
      continue;
    }
    const item = words[offset + 7];
    if (item !== 0xffffffff) candidates.push(item);
    node++;
  }
  return candidates.sort((a, b) => a - b);
}

test("a skipped subtree cannot hide a later body intersected by the ray", () => {
  const boxes = [7, -5, 6, -4, 4, 9].map((y, x) =>
    new Box3(new Vector3(x, y, -1), new Vector3(x + 1, y + 2, 1)));
  const ray = new Ray(new Vector3(-2, 7.5, 0), new Vector3(1, 0, 0));
  expect(candidateBoxes(boxes, ray)).toEqual([0, 2]);

  // The same body slot moves into the ray and then leaves the scene.
  boxes[3].translate(new Vector3(0, 11, 0));
  expect(candidateBoxes(boxes, ray)).toEqual([0, 2, 3]);
  boxes.splice(2, 1);
  expect(candidateBoxes(boxes, ray)).toEqual([0, 2]);
});

test("the last 0.25 mm of caster motion invalidates both shadow edges before rest", () => {
  const localBounds = new Box3(new Vector3(0, 0, 0), new Vector3(1, 1, 1));
  const body = { localBounds, bounds: localBounds.clone(), pose: new Float32Array([0, 0, 0, 1, 0, 0, 0, 1]) };
  const stoppedPose = new Float32Array([0.00025, 0, 0, 0, 0, 0, 1]);
  const dirty: Box3[] = [];
  expect(updateCasterPose(body, stoppedPose, dirty)).toBe(true);
  const receiverRay = (x: number) => new Ray(new Vector3(x, -1, 0.5), new Vector3(0, 1, 0));
  expect(candidateBoxes(dirty, receiverRay(0.000125))).toEqual([0]);
  expect(candidateBoxes(dirty, receiverRay(1.000125))).toEqual([1]);
  dirty.length = 0;
  expect(updateCasterPose(body, stoppedPose, dirty)).toBe(false);
  expect(dirty).toHaveLength(0);
});
