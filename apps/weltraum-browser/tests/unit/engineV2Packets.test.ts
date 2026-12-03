import { Vector3 } from "three";
import { afterEach, expect, it, vi } from "vitest";
import { createParticles } from "../../src/engine-v2/particles";

afterEach(() => vi.unstubAllGlobals());

it("keeps a waiting packet at the core position until the empty snapshot clears it", () => {
  vi.stubGlobal("window", { devicePixelRatio: 1 });
  const context = { setTransform: vi.fn(), clearRect: vi.fn(), fillRect: vi.fn(), fillStyle: "" };
  const canvas = {
    clientWidth: 100, clientHeight: 100, width: 100, height: 100,
    getContext: () => context,
  } as unknown as HTMLCanvasElement;
  const layer = createParticles(canvas, false);
  const view = { eye: new Vector3(), right: new Vector3(1, 0, 0), up: new Vector3(0, 1, 0),
    forward: new Vector3(0, 0, 1), tangent: 1 };
  const snapshot = {
    particlePositions: Float32Array.of(1, 1, 5),
    particleCellCounts: Uint32Array.of(8),
    particleMaterialIds: Uint8Array.of(1),
  };
  for (let frame = 0; frame < 60; frame++) {
    layer.replace(snapshot);
    layer.render(view);
  }
  expect(context.fillRect).toHaveBeenCalledTimes(60);
  expect(context.fillRect.mock.calls.every(rect => rect.join(",") === "58.75,38.75,2.5,2.5")).toBe(true);
  expect(context.fillStyle).toBe("#80776a");

  layer.replace({
    particlePositions: new Float32Array(),
    particleCellCounts: new Uint32Array(),
    particleMaterialIds: new Uint8Array(),
  });
  layer.render(view);
  expect(context.clearRect).toHaveBeenCalledTimes(61);
  expect(context.fillRect).toHaveBeenCalledTimes(60);
});
