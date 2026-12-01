import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { expect, test, vi } from "vitest";
import { lagoonModelPalette } from "../../src/engine-v2/lagoonPlantModels";
import { loadSitePlants, sitePlantPalette } from "../../src/engine-v2/sitePlants";
import desert from "../../src/engine-v2/terrains/wueste-plants.json";

test("compiled desert meshes and authored placements use the delivery palette and world coordinates", async () => {
  const bytes = await readFile(new URL("../../src/engine-v2/terrains/wueste-plants.bin", import.meta.url));
  expect(createHash("sha256").update(bytes).digest("hex")).toBe(desert.geometrySha256);
  const fetch = vi.spyOn(globalThis, "fetch").mockImplementation(async () => new Response(Uint8Array.from(bytes)));
  const unexpectedSurface = () => { throw Error("Authored placements already have their delivery height"); };
  try {
    expect(sitePlantPalette("lagune-plants")).toEqual(lagoonModelPalette);
    expect(sitePlantPalette(null)).toEqual([]);
    const palette = sitePlantPalette("wueste-plants");
    expect(palette).toEqual(desert.paletteRgb.map(color => color.map(byte => byte / 255)));
    const paletteStart = 3;
    for (const reduced of [true, false]) {
      const { count, templateCount, groups } = await loadSitePlants("wueste-plants", paletteStart, -Infinity, 0, unexpectedSurface, reduced);
      expect([count, templateCount, groups.length]).toEqual([1465, 48, 47]);
      const rows = [];
      for (const group of groups) {
        const model = desert.models[group.templateId as keyof typeof desert.models];
        expect(group.vertices.length).toBe(model.lods[reduced ? 1 : 0].quads * 24);
        for (let i = 3; i < group.vertices.length; i += 24) {
          const color = Math.floor(group.vertices[i] / 8) - paletteStart;
          if (!palette[color]) throw Error(`Invalid mesh color for ${group.templateId}`);
        }
        for (let i = 0; i < group.instances.length; i += 6) {
          const [x, y, z, scale, cos, sin] = group.instances.subarray(i, i + 6);
          expect(scale).toBe(1);
          rows.push([group.templateId, x*8, y*8, z*8, cos, sin].join("|"));
        }
      }
      // Direct NPZ read of all three patches, moved by [448, 60, 448] m with right-handed Y yaw.
      expect(createHash("sha256").update(rows.sort().join("\n")).digest("hex"))
        .toBe("1c51731f28bb9b8c0b6fd391783225d653c7d8ed3b333306d47c7a50ef2694cc");
    }
  } finally {
    fetch.mockRestore();
  }
});
