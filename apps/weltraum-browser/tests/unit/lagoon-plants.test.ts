import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { expect, test, vi } from "vitest";
import manifest from "../../src/engine-v2/lagoon-plant-models.json";
import { lagoonPlants } from "../../src/engine-v2/lagoonPlants";
import { lagoonDefaultSeed, lagoonTerrain } from "../../src/engine-v2/lagoonTerrain";
import type { LagoonPlantModel, LagoonPlantShape } from "../../src/engine-v2/lagoonPlantModels";
import { loadLagoonPlantModels } from "../../src/engine-v2/lagoonPlantModels";

const binaryPath = fileURLToPath(new URL("../../src/engine-v2/lagoon-plant-models.bin", import.meta.url));

test("native wall flora occupies dry sheltered shelves and vines hang from exposed rock", async () => {
  const binary = await readFile(binaryPath);
  const fetch = vi.spyOn(globalThis,"fetch").mockResolvedValue(new Response(Uint8Array.from(binary)));
  const shape = await loadLagoonPlantModels(0).finally(()=>fetch.mockRestore());
  const terrain=lagoonTerrain(lagoonDefaultSeed);
  const {shelfGroups}=lagoonPlants(lagoonDefaultSeed,terrain.placementSurface,shape,false,terrain.surface,terrain);
  let sheltered=0;
  for (const {templateId,instances} of shelfGroups) {
    for (let i=0;i<instances.length;i+=6) {
      const [x,y,z,scale,c,s]=instances.subarray(i,i+6);
      expect(scale).toBe(1);
      expect(Math.abs(c)+Math.abs(s)).toBe(1);
      const spans=terrain.rockColumn(x,z)??[];
      if (templateId==="P14_v03") {
        expect(y-manifest.models[templateId].boundsMeters[1]).toBeGreaterThan(3);
      } else {
        expect(terrain.baseHeight(x,z)===y || spans.some(span=>span.top===y)).toBe(true);
        if (spans.some(span=>span.bottom>y)) sheltered++;
      }
      let actualContacts=0;
      const {lods,anchorCells}=manifest.models[templateId], pitch=manifest.pitchMeters;
      for (let q=lods[0].offset; q<lods[0].offset+7*lods[0].quads; q+=7) {
        const face=binary[q+5];
        if (templateId==="P14_v03" && face>>1!==1) {
          const axis=face>>1, sign=face%2 ? 1 : -1;
          const px=(binary[q]-anchorCells[0]+(axis===0 ? sign*.01 : .5))*pitch;
          const pz=(binary[q+2]-anchorCells[2]+(axis===2 ? sign*.01 : .5))*pitch;
          const top=(binary[q+1]-anchorCells[1]+binary[q+(axis===0 ? 3 : 4)])*pitch;
          const wx=x+c*px-s*pz,wz=z+s*px+c*pz;
          if (top>=-1 && (terrain.baseHeight((Math.floor(wx/.125)+.5)*.125,(Math.floor(wz/.125)+.5)*.125)>=y+top
            || terrain.rockColumn(wx,wz)?.some(span=>span.bottom<=y+top-.001 && span.top>=y+top)))
            actualContacts++;
        }
        if (face!==2 && face!==3) continue;
        const localY=(binary[q+1]-anchorCells[1])*pitch;
        // Check a material point just inside each authored horizontal face.
        const localX=(binary[q]-anchorCells[0]+.5)*pitch, localZ=(binary[q+2]-anchorCells[2]+.5)*pitch;
        const px=(Math.floor((x+c*localX-s*localZ)/.125)+.5)*.125;
        const pz=(Math.floor((z+s*localX+c*localZ)/.125)+.5)*.125;
        const inside=y+localY+(face===2 ? .01 : -.01);
        const base=terrain.baseHeight(px,pz), rock=terrain.rockColumn(px,pz)??[];
        if (base>inside || rock.some(span=>span.bottom<=inside && inside<span.top)) throw Error(`Buried ${templateId} at ${x},${y},${z}`);
        if (localY===0 && (templateId==="P14_v03" ? face===3 && rock.some(span=>span.bottom===y)
          : face===2 && (base===y || rock.some(span=>span.top===y)))) actualContacts++;
      }
      expect(actualContacts).toBeGreaterThan(0);
    }
  }
  console.info("Wall flora",shelfGroups.map(g=>[g.templateId,g.instances.length/6]),{sheltered});
  expect(shelfGroups.some(g=>g.templateId.startsWith("P08"))).toBe(true);
  expect(shelfGroups.some(g=>g.templateId.startsWith("P26"))).toBe(true);
  expect(shelfGroups.some(g=>g.templateId==="P14_v03")).toBe(true);
  expect(sheltered).toBeGreaterThan(0);
},30_000);

test("lagoon vegetation uses verified source models at unit scale and quarter turns", async () => {
  const binary = await readFile(binaryPath);
  expect(createHash("sha256").update(binary).digest("hex")).toBe(manifest.geometrySha256);
  expect(createHash("sha256").update(binary.subarray(0, 766178)).digest("hex"))
    .toBe("d859f5d6b71ad4691de664e4ce5f86379cb9b41f73c8d6ee4168af77e722d856");
  expect(manifest.pitchMeters).toBe(0.0625);

  const rendered = new Set<LagoonPlantModel>();
  const shape: LagoonPlantShape = (id, detail) => {
    const model = manifest.models[id];
    expect(model).toBeDefined();
    expect(model.lods[detail]).toBeDefined();
    rendered.add(id);
    return new Float32Array(24);
  };
  const surface = lagoonTerrain(lagoonDefaultSeed).surface;
  const quarterTurns = new Set(["1,0", "0,1", "-1,0", "0,-1"]);
  for (const reduced of [false, true]) {
    const plants = lagoonPlants(lagoonDefaultSeed, surface, shape, reduced);
    expect(plants.groups.length).toBeGreaterThan(0);
    for (const group of plants.groups) {
      expect(group.templateId).toBeDefined();
      for (let i = 0; i < group.instances.length; i += 6) {
        expect(group.instances[i + 3]).toBe(1);
        expect(quarterTurns.has(`${group.instances[i + 4]},${group.instances[i + 5]}`)).toBe(true);
      }
    }
  }
  expect(rendered.size).toBeGreaterThanOrEqual(25);
  for (const id of ["P05_v05", "P05_v06", "P16_v06", "P16_v07", "P20_v06", "P20_v07",
    "P22_v06", "P22_v07", "P24_v06", "P24_v07"] as const) {
    expect(rendered.has(id)).toBe(true);
  }

  const colors = manifest.paletteRgb.length;
  for (const id of rendered) {
    const model = manifest.models[id];
    expect(model.boundsMeters.every(value => Number.isInteger(value / manifest.pitchMeters))).toBe(true);
    expect(model.lods.every(lod => lod.pitchMeters === 0.0625 || lod.pitchMeters === 0.125)).toBe(true);
    expect(new Set(model.lods.map(lod => lod.offset)).size).toBeLessThanOrEqual(2);
    for (const lod of model.lods) {
      expect(lod.offset + lod.quads * 7).toBeLessThanOrEqual(binary.length);
      for (let offset = lod.offset; offset < lod.offset + lod.quads * 7; offset += 7) {
        expect(binary[offset + 5]).toBeLessThan(6);
        expect(binary[offset + 6]).toBeLessThan(colors);
        expect(binary[offset + 3]).toBeGreaterThan(0);
        expect(binary[offset + 4]).toBeGreaterThan(0);
      }
    }
  }
}, 30_000);
