import { lagoonModelPalette, loadLagoonPlantModels, loadPlantMeshes, type PlantMeshCatalog } from "./lagoonPlantModels";
import type { PlantDataset } from "./lagoonPlants";
import type { LagoonTerrain } from "./lagoonTerrain";
import { terrainHash } from "./terrains/materialTerrain";

interface InstanceDataset extends PlantMeshCatalog {
  schema: "voxel-plant-instances-v1";
  geometry: string;
  paletteRgb: number[][];
  positionQuantumMeters: number;
  originMeters: number[];
  modelOrder: string[];
  models: PlantMeshCatalog["models"] & Record<string, { canopy?: { height: number; radius: number } }>;
  instances: number[][];
}

const datasets = import.meta.glob<PlantDataset | InstanceDataset>("./terrains/*-plants.json", { eager: true, import: "default" });
const geometryUrls = import.meta.glob<string>("./terrains/*-plants.bin", { eager: true, query: "?url", import: "default" });
// Positive yaw about +Y takes +X toward -Z in the plant shader's X/Z plane.
const turns = [[1, 0], [0, -1], [-1, 0], [0, 1]] as const;

function distribution(name: string | null) {
  if (name === null) return null;
  const data = datasets[`./terrains/${name}.json`];
  if (!data) throw Error(`Missing plant distribution: ${name}`);
  if ("schema" in data && data.schema !== "voxel-plant-instances-v1") throw Error("Unknown plant distribution schema");
  return data;
}

export function sitePlantPalette(name: string | null) {
  const data = distribution(name);
  if (!data) return [];
  return "schema" in data ? data.paletteRgb.map(([r, g, b]): readonly [number, number, number] => [r / 255, g / 255, b / 255])
    : lagoonModelPalette;
}

export async function loadSitePlants(name: string | null, paletteStart: number, waterY: number, seed: number,
    surface: (x: number, z: number) => number, reduced = false, groundHeight = surface, terrain?: LagoonTerrain) {
  const data = distribution(name);
  if (!data) return { count: 0, templateCount: 0, groups: [], shelfGroups: [] };
  if (!("schema" in data)) {
    const { placePlants } = await import("./lagoonPlants");
    return placePlants(data, waterY, seed, surface, await loadLagoonPlantModels(paletteStart), reduced, groundHeight, terrain);
  }
  const url = geometryUrls[`./terrains/${data.geometry}`];
  if (!url) throw Error(`Missing plant geometry: ${data.geometry}`);
  const mesh = await loadPlantMeshes(data, url, paletteStart);
  const groups = new Map<string, number[]>();
  const [ox, oy, oz] = data.originMeters;
  const pitch = data.positionQuantumMeters;
  for (const [model, x, y, z, turn] of data.instances) {
    const id = data.modelOrder[model];
    if (!data.models[id] || !turns[turn]) throw Error("Invalid plant instance model or rotation");
    const instances = groups.get(id) ?? [];
    const px=x*pitch-ox, pz=z*pitch-oz;
    const exterior=px<0 || pz<0 || px>=64 || pz>=64;
    const height=terrain?.materialAt && exterior ? groundHeight(px,pz) : y*pitch-oy;
    instances.push(px,height,pz,1,...turns[turn]);
    groups.set(id, instances);
  }
  let count=data.instances.length;
  if(terrain?.materialAt && name==="wueste-plants"){
    // Keep the three authored strips intact. Reuse their species frequencies,
    // with jittered positions and rotations beyond the fixed planting area.
    for(let z=-112;z<176;z+=4)for(let x=-112;x<176;x+=4){
      if(x>=-64 && x<128 && z>=0 && z<64)continue;
      const range=Math.max(-x,x-60,-z,z-60);
      if(range<8)continue;
      const mix=terrainHash(seed,x,z,0x445259);
      if((mix&255)>(reduced?136:224)-range)continue;
      const px=x+.5+((mix>>>8&255)%24)*.125,pz=z+.5+((mix>>>16&255)%24)*.125;
      const y=groundHeight(px,pz);
      if(!Number.isFinite(y) || terrain.materialAt(px,y-.01,pz)!==3)continue;
      const [model]=data.instances[terrainHash(seed,x,z,0x504c54)%data.instances.length];
      const id=data.modelOrder[model];
      const radius=data.models[id].canopy ? .625 : .25;
      if(Math.abs(y-groundHeight(px-radius,pz))>.125 || Math.abs(y-groundHeight(px+radius,pz))>.125 ||
         Math.abs(y-groundHeight(px,pz-radius))>.125 || Math.abs(y-groundHeight(px,pz+radius))>.125)continue;
      groups.get(id)!.push(px,y,pz,1,...turns[mix>>>30]);
      count++;
    }
  }
  return { count, templateCount: data.modelOrder.length, shelfGroups: [],
    groups: [...groups].map(([id, instances]) => {
      const model = data.models[id];
      return { templateId: id, treeTemplate: model.canopy ? id : undefined, canopy: model.canopy,
        vertices: mesh(id, reduced ? Math.min(1, model.lods.length - 1) : 0), instances: new Float32Array(instances) };
    }) };
}
