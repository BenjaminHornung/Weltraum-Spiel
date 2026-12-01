import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { expect, test, vi } from "vitest";
import { buildLandscape } from "../../src/engine-v2/lagoonLandscape";
import { loadLagoonPlantModels, type LagoonPlantShape } from "../../src/engine-v2/lagoonPlantModels";
import { placePlants } from "../../src/engine-v2/lagoonPlants";
import { lagoonTerrain, lagoonWaterY } from "../../src/engine-v2/lagoonTerrain";
import dataset from "../../src/engine-v2/terrains/lagune-plants.json";

test.each([
  [17845293, "aeafeb6d34801c52dae06a0df2c999282a2d0a77f274fd7b7f59f428bf596ef0", "7d5ce08d92108e558039f003e1758512257225adcc962e2df78340d936e1c76c"],
  [781346, "c1a65e432bc110f4b8c74dea57e29cbcf1eb10e3629ff7ad640a3e8bd700d39e", "bd3139697c29393572f606fb1d584d5c5de89f0db733f3d8e9e51614a0d5a6c7"],
] as const)("plant data reproduces the original group order and instance bytes for seed %i", async (seed, medium, high) => {
  const bytes = await readFile(new URL("../../src/engine-v2/lagoon-plant-models.bin", import.meta.url));
  const fetch = vi.spyOn(globalThis, "fetch").mockResolvedValue(new Response(Uint8Array.from(bytes)));
  const mesh = await loadLagoonPlantModels(0).finally(() => fetch.mockRestore());
  const terrain = lagoonTerrain(seed);
  const land = buildLandscape(terrain, lagoonWaterY - 8);
  for (const reduced of [true, false]) {
    const lods = new Map<Float32Array, string>();
    const shape: LagoonPlantShape = (id, level) => {
      const vertices = mesh(id, level);
      lods.set(vertices, `${id}-${level}`);
      return vertices;
    };
    const plants = placePlants(dataset, lagoonWaterY, seed, land.placementSurface, shape, reduced, land.surface, terrain);
    const hash = createHash("sha256");
    hash.update(JSON.stringify([plants.count, plants.templateCount, plants.shelfGroups.length]));
    for (const group of plants.groups) {
      hash.update(JSON.stringify([group.templateId, group.treeTemplate, group.canopy, lods.get(group.vertices), group.instances.length]));
      hash.update(new Uint8Array(group.instances.buffer, group.instances.byteOffset, group.instances.byteLength));
    }
    expect(hash.digest("hex")).toBe(reduced ? medium : high);
  }
}, 60_000);

test("a scene without plant data does not sample the terrain or request any model", () => {
  const unexpected = () => { throw Error("Unexpected plant placement"); };
  expect(placePlants(null, 0, 1, unexpected, unexpected)).toEqual({ count: 0, templateCount: 0, groups: [], shelfGroups: [] });
});

test("a dataset selects its own tree on a dry site outside all lagoon regions", () => {
  const site = { id: "P10_v02", x: 2000, z: 3000 };
  const custom = { ...dataset, scatter: { ...dataset.scatter, limit: 0 }, matureSites: [site] };
  const surface = (x: number, z: number) => Math.hypot(x - site.x, z - site.z) < 4 ? 10 : 0;
  const shape: LagoonPlantShape = () => new Float32Array();
  const result = placePlants(custom, 5, 1, surface, shape);
  expect(result.count).toBe(1);
  expect(result.groups.map(group => group.templateId)).toEqual([site.id]);
  expect([...result.groups[0].instances.subarray(0, 3)]).toEqual([site.x, 10, site.z]);
});
