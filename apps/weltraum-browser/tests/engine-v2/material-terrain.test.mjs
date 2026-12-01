import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import test from "node:test";
import descriptor from "../../src/engine-v2/terrains/wueste-profile.json" with { type: "json" };
import { blockTerrainAtlas, coreMaterialColumns, loadTerrainProfileAssets, parseTerrainProfile, terrainBounds } from "../../src/engine-v2/terrains/terrainProfile.ts";
import { terrainForProfile } from "../../src/engine-v2/lagoonTerrain.ts";
import { buildLandscape } from "../../src/engine-v2/lagoonLandscape.ts";

test("Wüstenimport erhält Kernmaterialien, Außenhöhlen, native Höhen und Liefergrenzen", async () => {
  const profile = parseTerrainProfile(descriptor);
  await loadTerrainProfileAssets(profile, async url => new Uint8Array(await readFile(url)).buffer);
  const terrain = terrainForProfile(2101, profile);
  const { offsets, runs } = coreMaterialColumns(profile);
  const cells = Buffer.alloc(512 * 128 * 512);
  for (let z = 0; z < 512; z++) for (let x = 0; x < 512; x++) {
    const column = x + 512 * z;
    let start = 0;
    for (let i = offsets[column]; i < offsets[column + 1]; i++) {
      const stop = runs[i] >>> 8;
      assert.ok(stop > start && stop <= 128);
      for (let y = start; y < stop; y++) cells[x + 512 * (y + 128 * z)] = runs[i] & 255;
      start = stop;
    }
    assert.equal(start, 128);
  }
  // Independent dense read of cube_64.hvxpack block rows 19..26, source material IDs.
  assert.equal(createHash("sha256").update(cells).digest("hex"), "ab14674978cc501fb94c9a4b0786022ba96ac05a479d75b70e176860222d88ea");
  assert.deepEqual(blockTerrainAtlas(profile).originCells, [-512, -304, 0]);
  assert.deepEqual(terrainBounds(profile), { minX: -448, minZ: -448, maxX: 552, maxZ: 552 });
  for (const [x, z, bottom, top] of [[-44.3125,11.5625,6.875,7.5],[117.5625,9.8125,5.75,5.875]]) {
    assert.equal(terrain.baseHeight(x, z), 4);
    assert.deepEqual(terrain.rockColumn(x, z), [{ bottom, top }]);
    assert.equal(terrain.rockTile(x, z), true);
    assert.equal(terrain.materialAt(x, bottom - .0625, z), 0);
    assert.equal(terrain.materialAt(x, bottom + .0625, z), 1);
    assert.equal(terrain.surface(x, z), top);
  }
  assert.equal(terrain.materialAt(.6875, 13.1875, 29.1875), 3);
  assert.equal(terrain.surface(-298, -242.125), 22.625);
  assert.equal(terrain.materialAt(-298, 4, -242.125), undefined);
  assert.equal(terrain.surface(177, -57.375), 8.75);
  assert.equal(terrain.surface(552, 552), 12.875);
  assert.ok(Number.isNaN(terrain.surface(552.01, 552)));
  const { chunks, placementSurface } = buildLandscape(terrain, 0, terrainBounds(profile));
  let xmin = Infinity, zmin = Infinity, xmax = -Infinity, zmax = -Infinity;
  for (const { faces } of chunks.values()) {
    for (let i = 0; i < faces.length; i += 6) {
      const x = faces[i], y = faces[i + 1], z = faces[i + 2], face = faces[i + 3];
      const w = faces[i + 4], h = faces[i + 5];
      assert.ok(Number.isFinite(y) && w > 0 && h > 0);
      xmin = Math.min(xmin, x);
      zmin = Math.min(zmin, z);
      xmax = Math.max(xmax, x + (face < 2 ? 0 : face < 4 ? h : w));
      zmax = Math.max(zmax, z + (face < 2 ? h : face < 4 ? w : 0));
    }
  }
  assert.deepEqual([xmin, zmin, xmax, zmax], [-448, -448, 552, 552]);
  assert.equal(placementSurface(552.01, 552), 0);
});
