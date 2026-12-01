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
  state_hash(): string;
  free(): void;
}

interface CityCore {
  default(options: { module_or_path: string }): Promise<unknown>;
  CityViewWorld: new(seed: bigint, bytes: Uint8Array) => CityWorld;
  World: { material_id(name: string): number };
}

export interface CityIdleStep extends Pick<StepReport, "step" | "totalMs" | "physicsMs" | "initialCells"
  | "terrainCells" | "bodyCells" | "particleCells" | "directRemovedCellsTotal" | "unspawnedCells"
  | "activeBodies" | "bodyCount"> {
  stateHash?: string;
}

export type CityViewUpdate =
  | { type: "advanced"; step: number; samples: CityIdleStep[] }
  | { type: "ready"; mesh: CityMesh; occupiedCells: number; step: number }
  | { type: "error"; message: string };

export interface CityViewStart {
  moduleUrl: string;
  wasmUrl: string;
  measure: boolean;
}

const worker = self as unknown as {
  onmessage: ((event: MessageEvent<CityViewStart | number>) => void) | null;
  postMessage(update: CityViewUpdate, transfer?: ArrayBuffer[]): void;
};

function assertIdle(changes: CityChanges) {
  if (changes.body_ids().length || changes.removed_ids().length || changes.particle_cell_counts().length) {
    throw new Error("Die Stadtansicht erwartet eine ruhende Ausgangsszene.");
  }
}

async function load({ moduleUrl, wasmUrl, measure }: CityViewStart) {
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
      let step = 0;
      function advance(count: number) {
        const samples: CityIdleStep[] = [];
        for (let i = 0; i < count; i++) {
          const report = JSON.parse(world.step()) as StepReport;
          const delta = world.take_changes();
          try {
            assertIdle(delta);
            if (report.step !== step + 1 || report.terrainCells !== occupiedCells ||
                report.initialCells !== occupiedCells || report.bodyCount || report.particleCells ||
                report.stabilityReleasedCells || report.fragmentCellsTotal || report.directRemovedCellsTotal ||
                delta.block_keys().length || delta.material_block_keys().length) {
              throw new Error("Zellbilanz oder Ruhezustand der Stadt in Schritt " + report.step + " verletzt.");
            }
          } finally {
            delta.free();
          }
          step = report.step;
          if (measure && step <= 120) {
            samples.push({ step, totalMs:report.totalMs, physicsMs:report.physicsMs,
              initialCells:report.initialCells, terrainCells:report.terrainCells, bodyCells:report.bodyCells,
              particleCells:report.particleCells, directRemovedCellsTotal:report.directRemovedCellsTotal,
              unspawnedCells:report.unspawnedCells, activeBodies:report.activeBodies, bodyCount:report.bodyCount,
              stateHash:step === 120 ? world.state_hash() : undefined });
          }
        }
        return samples;
      }
      const buffers = new Set<ArrayBuffer>();
      for (const { bits } of mesh.lightBlocks) buffers.add(bits!.buffer as ArrayBuffer);
      for (const { faces, groupIds } of mesh.batches) {
        buffers.add(faces.buffer);
        buffers.add(groupIds.buffer);
      }
      worker.onmessage = ({ data }) => {
        try {
          if (typeof data !== "number" || !Number.isInteger(data) || data < 1 || data > 6) {
            throw new Error("Ungültige Zahl von Simulationsschritten.");
          }
          const samples = advance(data);
          worker.postMessage({ type:"advanced", step, samples });
        } catch (error) {
          worker.onmessage = null;
          world.free();
          postError(error);
        }
      };
      worker.postMessage({ type:"ready", mesh, occupiedCells, step }, [...buffers]);
    } finally {
      changes.free();
    }
  } catch (error) {
    worker.onmessage = null;
    world.free();
    throw error;
  }
}

function postError(error: unknown) {
  worker.postMessage({ type:"error", message:error instanceof Error ? error.message : String(error) });
}

worker.onmessage = ({ data }) => {
  worker.onmessage = null;
  if (typeof data === "number") return postError("Stadt wurde noch nicht geladen.");
  void load(data).catch(postError);
};
