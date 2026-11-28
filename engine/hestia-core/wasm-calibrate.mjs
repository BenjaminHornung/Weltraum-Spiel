import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { setTimeout } from "node:timers/promises";

const [variant, shape, rawLimit, rawSteps, mode] = process.argv.slice(2);
const limit = Number(rawLimit);
const steps = Number(rawSteps);
assert.ok(variant === "scalar" || variant === "simd", "variant: scalar or simd");
assert.ok(shape === "voxels" || shape === "compound", "shape: voxels or compound");
assert.ok(Number.isInteger(limit) && limit >= 1 && limit <= 200, "limit: 1–200");
assert.ok(Number.isInteger(steps) && steps >= limit, "steps must be at least the body limit");
assert.ok(mode === undefined || mode === "probe", "mode: probe or omitted for paced run");

const directory = new URL(`../../apps/weltraum-browser/public/engine-v2/${variant}/`, import.meta.url);
const { default: init, World } = await import(new URL("hestia_core.js", directory));
await init({ module_or_path: await readFile(new URL("hestia_core_bg.wasm", directory)) });
const world = new World(17845293n, shape === "voxels" ? 1 : 0, 1);
world.configure_work(3.5, 8, limit);
world.take_changes().free();
const reports = [];
try {
  const start = performance.now();
  let deadline = start;
  for (let index = 0; index < steps; index++) {
    if (mode !== "probe") {
      const delay = deadline - performance.now();
      if (delay > 0) await setTimeout(delay);
    }
    const beforeStep = performance.now();
    const report = JSON.parse(world.step());
    reports.push(report);
    world.take_changes().free();
    deadline = Math.max(deadline + 1000 / 60, beforeStep);
  }
  const final = reports.at(-1);
  assert.equal(final.spawnedHaufenBodies, limit, "spawned body count");
  assert.ok(reports.every(report => report.activeBodies <= limit));
  if (mode === "probe") {
    console.log(JSON.stringify({
      variant, shape, limit, steps,
      overWall: final.escapedOverWall,
      throughWall: final.escapedThroughWall,
      throughFloor: final.escapedThroughFloor,
      heightM: final.haufenHeightM,
    }));
  } else {
    const elapsedMs = performance.now() - start;
    console.log(JSON.stringify({ variant, shape, limit, stepCount: steps, elapsedMs,
      timeScale: (steps / 60) / (elapsedMs / 1000), stepTimes: reports }));
  }
} finally {
  world.free();
}
