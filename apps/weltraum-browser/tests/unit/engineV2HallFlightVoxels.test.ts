import { afterEach, expect, it, vi } from "vitest";
import { createFlightVoxels, coreFlightPaletteWGSL } from "../../src/engine-v2/flightVoxels";

afterEach(() => vi.unstubAllGlobals());

it("keeps a waiting Hall packet as one material-colored cube and clears it on the next empty snapshot", () => {
  vi.stubGlobal("GPUBufferUsage", { VERTEX: 1, COPY_DST: 2 });
  const buffers: { destroy: ReturnType<typeof vi.fn> }[] = [];
  const createBuffer = vi.fn(() => {
    const buffer = { destroy: vi.fn() };
    buffers.push(buffer);
    return buffer;
  });
  const writes: number[][] = [];
  const writeBuffer = vi.fn((_buffer, _offset, data: Float32Array, start: number, length: number) => {
    writes.push([...data.subarray(start, start + length)]);
  });
  const layer = createFlightVoxels({ createBuffer, queue: { writeBuffer } } as unknown as GPUDevice);
  const draw = vi.fn();
  const setVertexBuffer = vi.fn();
  const pass = { draw, setVertexBuffer } as unknown as GPURenderPassEncoder;
  const waiting = {
    particlePositions: Float32Array.of(1, 2, 3),
    particleCellCounts: Uint32Array.of(8),
    particleMaterialIds: Uint8Array.of(5),
  };
  expect(layer.update(waiting)).toBe(true);
  expect(writes).toEqual([[1, 2, 3, 0.25, 5]]);
  expect(coreFlightPaletteWGSL).toContain("case 5: { return vec3f(0.65098039, 0.43137255, 0.32941176); }");
  for (let frame = 0; frame < 60; frame++) {
    expect(layer.update(waiting)).toBe(false);
    expect(layer.visible).toBe(true);
    layer.draw(pass);
  }
  expect(draw).toHaveBeenCalledTimes(60);
  expect(draw).toHaveBeenLastCalledWith(36, 1);
  expect(setVertexBuffer).toHaveBeenLastCalledWith(0, buffers[0]);
  expect(createBuffer).toHaveBeenCalledTimes(1);
  expect(writeBuffer).toHaveBeenCalledTimes(1);
  expect(layer.update({ ...waiting, particlePaletteIds: Uint8Array.of(12) })).toBe(true);
  expect(writes.at(-1)).toEqual([1, 2, 3, 0.25, 12]);

  expect(layer.update({
    particlePositions: new Float32Array(), particleCellCounts: new Uint32Array(), particleMaterialIds: new Uint8Array(),
  })).toBe(true);
  expect(layer.visible).toBe(false);
  layer.draw(pass);
  expect(draw).toHaveBeenCalledTimes(60);
  expect(buffers[0].destroy).not.toHaveBeenCalled();

  layer.update({
    particlePositions: Float32Array.of(1, 2, 3, 4, 5, 6),
    particleCellCounts: Uint32Array.of(8, 1), particleMaterialIds: Uint8Array.of(5, 1),
  });
  expect(buffers[0].destroy).toHaveBeenCalledTimes(1);
  layer.dispose();
  expect(buffers[1].destroy).toHaveBeenCalledTimes(1);
});
