import catalog from "../city/city-block.json" with { type: "json" };
import type { StepReport } from "../protocol";
import { fetchCityBlockBytes, projectCityTerrain, type CityMesh } from "./stadtblock";

interface CityChanges {
  block_keys(): Int32Array;
  block_bits(): Uint8Array;
  material_block_keys(): Int32Array;
  material_block_offsets(): Uint32Array;
  material_block_values(): Uint8Array;
  body_ids(): Uint32Array;
  removed_ids(): Uint32Array;
  particle_cell_counts(): Uint32Array;
  free(): void;
}

interface CityWorld {
  take_changes(): CityChanges;
  step(): string;
  free(): void;
}

interface CityCore {
  default(options: { module_or_path: string }): Promise<unknown>;
  CityViewWorld: new(seed: bigint, bytes: Uint8Array) => CityWorld;
  World: { material_id(name: string): number };
}

export type CityViewUpdate =
  | { type: "ready"; mesh: CityMesh; occupiedCells: number; step: number }
  | { type: "error"; message: string };

export interface CityViewStart {
  moduleUrl: string;
  wasmUrl: string;
}

const worker = self as unknown as {
  onmessage: ((event: MessageEvent<CityViewStart>) => void) | null;
  postMessage(update: CityViewUpdate, transfer?: ArrayBuffer[]): void;
};

function assertIdle(changes: CityChanges) {
  if (changes.body_ids().length || changes.removed_ids().length || changes.particle_cell_counts().length) {
    throw new Error("Die Stadtansicht erwartet eine ruhende Ausgangsszene.");
  }
}

async function load({ moduleUrl, wasmUrl }: CityViewStart) {
  const [bytes, module] = await Promise.all([
    fetchCityBlockBytes(),
    import(/* @vite-ignore */ moduleUrl) as Promise<CityCore>,
  ]);
  await module.default({ module_or_path:wasmUrl });
  const palette = new Uint8Array(256);
  for (const { id, name } of catalog.materials) palette[module.World.material_id(name === "Erde" ? "stone" : name)] = id;
  const world = new module.CityViewWorld(17845293n, new Uint8Array(bytes));
  try {
    const changes = world.take_changes();
    try {
      assertIdle(changes);
      const { mesh, occupiedCells } = projectCityTerrain({
        blockKeys: changes.block_keys(),
        blockBits: changes.block_bits(),
        materialBlockKeys: changes.material_block_keys(),
        materialBlockOffsets: changes.material_block_offsets(),
        materialBlockValues: changes.material_block_values(),
      }, palette);
      const report = JSON.parse(world.step()) as StepReport;
      const afterStep = world.take_changes();
      try {
        assertIdle(afterStep);
        if (afterStep.block_keys().length || afterStep.material_block_keys().length || report.terrainCells !== occupiedCells) {
          throw new Error("Der Stadt-Snapshot stimmt nicht mit dem ruhenden Kernzustand überein.");
        }
      } finally {
        afterStep.free();
      }
      const buffers = new Set<ArrayBuffer>();
      for (const { bits } of mesh.lightBlocks) buffers.add(bits!.buffer as ArrayBuffer);
      for (const { faces, groupIds } of mesh.batches) {
        buffers.add(faces.buffer);
        buffers.add(groupIds.buffer);
      }
      worker.postMessage({ type:"ready", mesh, occupiedCells, step:report.step }, [...buffers]);
    } finally {
      changes.free();
    }
  } finally {
    world.free();
  }
}

worker.onmessage = ({ data }) => {
  worker.onmessage = null;
  void load(data).catch(error => worker.postMessage({
    type:"error", message:error instanceof Error ? error.message : String(error),
  }));
};
