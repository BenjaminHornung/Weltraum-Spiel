export type Cell = [number, number, number];
export type EditKind = "cut" | "grenade" | "sphere";
export type TerrainKind = "sprengplatz" | "haufen";

export const cellMeters = 0.125;
export const blockSize = 16;
export const blockBytes = 512;
export const stepIntervalMs = 1000 / 60;
export const plannedMinimumTimeScale = 0.5;
export const sphereEdit = { radius: 14, impulse: 2 } as const;
export const clockMs = () => performance.timeOrigin + performance.now();

export interface StepReport {
  step: number;
  totalMs: number;
  generateMs: number;
  applyMs: number;
  connectivityMs: number;
  formationMs: number;
  rapierTransferMs: number;
  physicsMs: number;
  removedCells: number;
  newBodies: number;
  movingBodies: number;
  activeBodies: number;
  releasedBodies: number;
  releaseQueueLength: number;
  connectivityPending: number;
  generationPending: number;
  particles: number;
  returnedBodies: number;
  releaseMs: number;
  returnMs: number;
  spawnedHaufenBodies: number;
  escapedOverWall: number;
  escapedThroughWall: number;
  escapedThroughFloor: number;
  haufenHeightM: number;
}

export interface TimeScaleSample {
  startAt: number;
  steps: number;
  factor: number;
}

export type WorkerCommand =
  | { type: "start"; wasmUrl: string; shape: 0 | 1; terrain: TerrainKind; measure: boolean }
  | { type: "edit"; kind: EditKind; cell: Cell };

export interface Changes {
  blockKeys: Int32Array;
  blockBits: Uint8Array;
  bodyIds: Uint32Array;
  bodyOrigins: Int32Array;
  bodyOffsets: Uint32Array;
  bodyCells: Int32Array;
  removedIds: Uint32Array;
  particlePositions: Float32Array;
  particleVelocities: Float32Array;
  particleCellCounts: Uint32Array;
}

export interface Poses {
  ids: Uint32Array;
  poses: Float32Array;
  sleeping: Uint8Array;
}

export type WorkerUpdate =
  | { type: "ready"; changes: Changes }
  | { type: "step"; report: StepReport; endedAt: number; startedAt: number; states: Poses; changes: Changes;
    edits: EditKind[]; timeScale: TimeScaleSample[] }
  | { type: "error"; message: string };
