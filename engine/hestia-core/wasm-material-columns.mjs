import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import profile from "../../apps/weltraum-browser/src/engine-v2/terrains/wueste-profile.json" with { type: "json" };
import site from "../../apps/weltraum-browser/src/engine-v2/terrains/wueste-site.json" with { type: "json" };
import { coreMaterialColumns, loadTerrainProfileAssets } from "../../apps/weltraum-browser/src/engine-v2/terrains/materialTerrain.ts";

await loadTerrainProfileAssets(profile, async url => new Uint8Array(await readFile(url)).buffer);
const { offsets, runs } = coreMaterialColumns(profile);
const variants = [];
for (const variant of ["scalar", "simd"]) {
  const dir = new URL(`../../apps/weltraum-browser/public/engine-v2/${variant}/`, import.meta.url);
  const { World, default: init } = await import(new URL("hestia_core.js", dir));
  const bytes = await readFile(new URL("hestia_core_bg.wasm", dir));
  await init({ module_or_path: bytes });
  const palette = Uint8Array.of(World.material_id("air"), World.material_id("stone"), 0, World.material_id("sand"));
  const bad = runs.slice();
  bad[0] = 0;
  assert.throws(() => World.material_columns(7n, offsets, bad, palette), /out of order/);
  assert.throws(() => World.material_columns(7n, offsets.subarray(1), runs, palette), /offsets/);
  assert.throws(() => World.material_columns(7n, offsets, runs, Uint8Array.of(0, 1, 0, 0)), /maps to air/);
  const world = World.material_columns(BigInt(site.defaultSeed), offsets, runs, palette);
  try {
    const counts = Array(palette.length).fill(0);
    for (let col = 0; col < offsets.length - 1; col++) {
      let y = 0;
      for (let i = offsets[col]; i < offsets[col + 1]; i++) {
        const end = runs[i] >>> 8;
        const source = runs[i] & 255;
        counts[source] += end - y;
        for (; y < end; y++) {
          assert.equal(world.terrain_material_at(col % 512, y, col >>> 9), palette[source]);
        }
      }
      assert.equal(y, 128);
    }
    const observation = { counts, solidCells: counts[1] + counts[3], massKg: (counts[1] * 2400 + counts[3] * 1200) / 512, initialHash: world.state_hash() };
    variants.push(observation);
    const initial = world.take_changes();
    const initialKeys = initial.material_block_keys();
    const initialOffsets = initial.material_block_offsets();
    assert.ok(initialKeys.length > 0);
    assert.deepEqual(initialKeys, initial.block_keys());
    assert.equal(initialOffsets.length, initialKeys.length / 3 + 1);
    assert.equal(initialOffsets[0], 0);
    assert.equal(initialOffsets.at(-1), initial.material_block_values().length);
    initial.free();
    let firstRelease, firstReturn, report, peakBodies = 0, peakParticles = 0;
    let updatedBlocks = 0, bodyMaterialCells = 0, sourceCheckedBodyCells = 0, newlyOccupiedSand = 0;
    let firstSandInAir;
    for (let step = 1; step <= 2400; step++) {
      report = JSON.parse(world.step());
      assert.equal(report.initialCells, observation.solidCells);
      assert.equal(report.initialMassKg, observation.massKg);
      assert.equal(report.directRemovedCellsTotal, 0);
      assert.equal(report.implicitLostCellsTotal, 0);
      assert.equal(report.terrainCells + report.looseCells + report.bodyCells + report.particleCells, report.initialCells);
      assert.equal(report.terrainMassKg + report.looseMassKg + report.bodyMassKg + report.particleMassKg, report.initialMassKg);
      if (report.releasedBodies || report.particleCells) firstRelease ??= step;
      if (report.returnedBodies) firstReturn ??= step;
      peakBodies = Math.max(peakBodies, report.bodyCount);
      peakParticles = Math.max(peakParticles, report.particleCells);
      const changes = world.take_changes();
      try {
        const keys = changes.material_block_keys(), starts = changes.material_block_offsets(), values = changes.material_block_values();
        assert.equal(starts.length, keys.length / 3 + 1);
        assert.equal(starts.at(-1), values.length);
        updatedBlocks += keys.length / 3;
        for (let b = 0; b < keys.length / 3; b++) {
          const block = values.subarray(starts[b], starts[b + 1]);
          assert.ok(block.length === 1 || block.length === 4096);
          for (let i = 0; i < 4096; i++) {
            const x = keys[b * 3] * 16 + (i & 15), y = keys[b * 3 + 1] * 16 + ((i >>> 4) & 15), z = keys[b * 3 + 2] * 16 + (i >>> 8);
            const id = block[block.length === 1 ? 0 : i];
            assert.equal(id, world.terrain_material_at(x, y, z));
            if (id !== palette[3]) continue;
            const col = x + z * 512;
            for (let r = offsets[col]; r < offsets[col + 1]; r++) {
              if (y >= (runs[r] >>> 8)) continue;
              if ((runs[r] & 255) === 0) {
                newlyOccupiedSand++;
                firstSandInAir ??= { step, x, y, z, material: id };
              }
              break;
            }
          }
        }
        const ids = changes.body_materials(), cells = changes.body_cells();
        assert.equal(ids.length, cells.length / 3);
        assert.ok(ids.every(id => id === palette[1] || id === palette[3]));
        if (!firstReturn) {
          const origins = changes.body_origins(), bodyOffsets = changes.body_offsets();
          for (let b = 0; b < origins.length / 3; b++) {
            for (let j = bodyOffsets[b]; j < bodyOffsets[b + 1]; j++) {
              const x = origins[3*b] + cells[3*j], y = origins[3*b+1] + cells[3*j+1], z = origins[3*b+2] + cells[3*j+2];
              const col = x + 512*z;
              let r = offsets[col];
              while (r < offsets[col + 1] && (runs[r] >>> 8) <= y) r++;
              assert.ok(r < offsets[col + 1]);
              assert.equal(ids[j], palette[runs[r] & 255]);
              sourceCheckedBodyCells++;
            }
          }
        }
        bodyMaterialCells += ids.length;
      } finally {
        changes.free();
      }
      if (firstRelease && report.restStableSteps >= 60) break;
    }
    console.log(JSON.stringify({ variant, wasmSha256: createHash("sha256").update(bytes).digest("hex"), seed: site.defaultSeed, ...observation, firstRelease, firstReturn, peakBodies, peakParticles, updatedBlocks, bodyMaterialCells, sourceCheckedBodyCells, newlyOccupiedSand, firstSandInAir, report, endHash: world.state_hash() }));
    assert.ok(updatedBlocks > 0 && sourceCheckedBodyCells > 0 && newlyOccupiedSand > 0, "expected real block, body, and returned sand observations");
    assert.ok(firstRelease, "imported detached cells must enter the release pipeline");
    assert.ok(report.restStableSteps >= 60, "expected 60 consecutive settled steps");
  } finally {
    world.free();
  }
}
assert.deepEqual(variants[0], variants[1]);
