import geometryUrl from "./lagoon-plant-models.bin?url";
import manifest from "./lagoon-plant-models.json";

export type LagoonPlantModel = keyof typeof manifest.models;
export type LagoonPlantShape = (model: LagoonPlantModel, detail: number) => Float32Array<ArrayBuffer>;

export const lagoonModelPalette = manifest.paletteRgb.map(([r, g, b]):
  readonly [number, number, number] => [r / 255, g / 255, b / 255]);

export interface PlantMeshCatalog {
  pitchMeters: number;
  geometryBytes: number;
  models: Record<string, {
    anchorCells: number[];
    lods: { offset: number; quads: number }[];
  }>;
}

const quadBytes = 7;
const corners = [0, 1, 2, 2, 1, 3];

export async function loadLagoonPlantModels(paletteStart: number): Promise<LagoonPlantShape> {
  return loadPlantMeshes(manifest, geometryUrl, paletteStart);
}

export async function loadPlantMeshes(catalog: PlantMeshCatalog, url: string, paletteStart: number) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`Plant geometry: HTTP ${response.status}`);
  const geometry = new Uint8Array(await response.arrayBuffer());
  if (geometry.byteLength !== catalog.geometryBytes) throw new Error("Incomplete plant geometry");

  const meshes = new Map<string, Float32Array<ArrayBuffer>>();
  // Shared LOD ranges return the same mesh so the scene can reuse one GPU buffer.
  return (id: string, detail: number) => {
    const model = catalog.models[id];
    const { offset, quads } = model.lods[detail];
    const key = `${offset}:${quads}`;
    const cached = meshes.get(key);
    if (cached) return cached;
    const [ax, ay, az] = model.anchorCells;
    const vertices = new Float32Array(quads * 24);
    let cursor = 0;
    for (let q = offset; q < offset + quads * quadBytes; q += quadBytes) {
      const x = (geometry[q] - ax) * catalog.pitchMeters;
      const y = (geometry[q + 1] - ay) * catalog.pitchMeters;
      const z = (geometry[q + 2] - az) * catalog.pitchMeters;
      const width = geometry[q + 3] * catalog.pitchMeters;
      const depth = geometry[q + 4] * catalog.pitchMeters;
      const face = geometry[q + 5];
      const axis = face >> 1;
      const u = (axis + 1) % 3, v = (axis + 2) % 3;
      const material = (paletteStart + geometry[q + 6]) * 8 + face;
      for (let i = 0; i < corners.length; i++) {
        const corner = corners[face & 1 ? i : 5 - i];
        vertices[cursor] = x;
        vertices[cursor + 1] = y;
        vertices[cursor + 2] = z;
        vertices[cursor + 3] = material;
        if (corner & 1) vertices[cursor + u] += width;
        if (corner & 2) vertices[cursor + v] += depth;
        cursor += 4;
      }
    }
    meshes.set(key, vertices);
    return vertices;
  };
}
