import { lagoonModelPalette, loadLagoonPlantModels, loadPlantMeshes, type PlantMeshCatalog } from "./lagoonPlantModels";
import type { PlantDataset } from "./lagoonPlants";
import type { LagoonTerrain } from "./lagoonTerrain";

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
    instances.push(x * pitch - ox, y * pitch - oy, z * pitch - oz, 1, ...turns[turn]);
    groups.set(id, instances);
  }
  return { count: data.instances.length, templateCount: data.modelOrder.length, shelfGroups: [],
    groups: [...groups].map(([id, instances]) => {
      const model = data.models[id];
      return { templateId: id, treeTemplate: model.canopy ? id : undefined, canopy: model.canopy,
        vertices: mesh(id, reduced ? Math.min(1, model.lods.length - 1) : 0), instances: new Float32Array(instances) };
    }) };
}
