import { describe, expect, it } from "vitest";
import { bodyMesh, TerrainProjection } from "../../src/engine-v2/terrain";
import { blockBytes } from "../../src/engine-v2/protocol";
import type { Changes } from "../../src/engine-v2/protocol";

// Face words are [x, y, z, side + 8 * material, width, height].
const materialsOf = (faces: Float32Array) => Array.from({ length: faces.length / 6 }, (_, i) => Math.floor(faces[i * 6 + 3] / 8));

describe("city material meshes", () => {
  const cells = Int32Array.from([0, 0, 0, 1, 0, 0, 2, 0, 0, 3, 0, 0]);

  it("keeps the face layout without materials", () => {
    expect(materialsOf(bodyMesh(cells).faces).every(id => id === 0)).toBe(true);
  });

  it("merges faces only within one material", () => {
    const plain = bodyMesh(cells).faces.length / 6;
    const split = bodyMesh(cells, Uint8Array.from([1, 1, 2, 2])).faces;
    expect(split.length / 6).toBeGreaterThan(plain);
    expect(new Set(materialsOf(split))).toEqual(new Set([1, 2]));
    const same = bodyMesh(cells, Uint8Array.from([3, 3, 3, 3])).faces;
    expect(same.length / 6).toBe(plain);
    expect(new Set(materialsOf(same))).toEqual(new Set([3]));
  });

  it("projects block materials into terrain faces", () => {
    const bits = new Uint8Array(blockBytes);
    bits[0] = 0b11; // cells x=0 and x=1 of the first row
    const values = new Uint8Array(4096);
    values[0] = 4;
    values[1] = 5;
    const changes = { blockKeys: Int32Array.of(0, 0, 0), blockBits: bits, materialBlockKeys: Int32Array.of(0, 0, 0),
      materialBlockOffsets: Uint32Array.of(0, 4096), materialBlockValues: values } as unknown as Changes;
    const projection = new TerrainProjection(true);
    projection.apply(changes);
    const { remesh } = projection.drain();
    const block = [...remesh][0];
    expect(new Set(materialsOf(projection.mesh(block)))).toEqual(new Set([4, 5]));
    expect(new Set(materialsOf(new TerrainProjection().mesh(block)))).toEqual(new Set([0]));

    const updated = values.slice();
    updated[0] = 6;
    projection.apply({ ...changes, blockKeys: new Int32Array(), blockBits: new Uint8Array(), materialBlockValues: updated });
    expect([...projection.drain().remesh].map(block => new Set(materialsOf(projection.mesh(block)))))
      .toEqual([new Set([5, 6])]);
  });
});
