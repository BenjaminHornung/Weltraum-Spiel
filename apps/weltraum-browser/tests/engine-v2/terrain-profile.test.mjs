import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import test from "node:test";
import { encodeTerrainForProfile, terrainForProfile } from "../../src/engine-v2/lagoonTerrain.ts";
import { lagoonProfile, parseTerrainProfile } from "../../src/engine-v2/terrains/terrainProfile.ts";

test("Lagune behält alle Kollisionsbytes für drei Seeds", () => {
  const profile = parseTerrainProfile(structuredClone(lagoonProfile));
  for (const [seed, digest] of [
    [17845293, "847e0d829c37b5b7ed44b31c81f38493b3fa4f2cd8c1c44e41ecbfad1f2ddbce"],
    [0, "c121a0be506badfe46645540aadcef5e4d8f6b2502c128e533352037afaf1216"],
    [4294967295, "be35d7d0cfdfcbd0f160a8a5091838f01d693c2a4c7f22a00b73b5f172c841a3"],
  ]) {
    assert.equal(createHash("sha256").update(encodeTerrainForProfile(seed, profile)).digest("hex"), digest);
  }
});

test("Zweites JSON-Profil verwendet dieselbe Höhe außen und im Kern", () => {
  const seed = 4294967295;
  const profile = parseTerrainProfile({ kind: "plane", heightMeters: 1.625 });
  const terrain = terrainForProfile(seed, profile);
  for (const [x, z] of [[4, 4], [-768, 302], [328, 976]]) {
    assert.equal(terrain.surface(x, z), 1.625);
    assert.equal(terrain.placementSurface(x, z), 1.625);
    assert.equal(terrain.rockColumn(x, z), undefined);
  }
  const bytes = encodeTerrainForProfile(seed, profile);
  assert.equal(bytes.length, 512 ** 2 + 4);
  assert.ok(bytes.subarray(0, 512 ** 2).every(height => height === 13));
  assert.deepEqual([...bytes.slice(-4)], [0x4c, 0x47, 0x4e, 1]);
  assert.throws(() => parseTerrainProfile({ kind: "plane", heightMeters: 1.62 }), /heightMeters/);
  const unknownRock = structuredClone(lagoonProfile);
  unknownRock.islands[0].profile = "missing";
  assert.throws(() => parseTerrainProfile(unknownRock), /islands/);
});
