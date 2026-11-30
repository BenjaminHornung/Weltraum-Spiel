export type Cell = [number, number, number];
export type TerrainEdit = { kind: "cut" | "grenade" | "sphere"; cell: Cell };
export type EngineEdit = TerrainEdit | { kind: "structure-blast" };
export type EditKind = EngineEdit["kind"];
export type StructureKind = "halle" | "turm";
export type TerrainKind = "sprengplatz" | "haufen" | "lagune" | StructureKind;
export type HaufenCount = 200 | 400 | 800;

export interface ScheduledSphere {
  step: number;
  cell: Cell;
}

export interface ReturnTransfer {
  bodyId: number;
  beforeCells: number;
  terrainCells: number;
  particleCells: number;
  beforeMassKg: number;
  terrainMassKg: number;
  particleMassKg: number;
}

export interface ReturnStats extends Omit<ReturnTransfer, "bodyId"> {
  bodies: number;
  terrainBodies: number;
  lostCells: number;
  gainedCells: number;
  lostMassKg: number;
  gainedMassKg: number;
  maxCellDeviation: number;
  meanCellDeviation: number;
  maxMassDeviationKg: number;
  meanMassDeviationKg: number;
}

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
  physicsReserveMs: number;
  removedCells: number;
  newBodies: number;
  movingBodies: number;
  activeBodies: number;
  bodyCount: number;
  releaseWaitMaxSteps: number;
  releaseWaitMeanSteps: number;
  oldestQueuedWaitSteps: number;
  overloadParticleFragments: number;
  releasedBodies: number;
  releaseQueueLength: number;
  connectivityPending: number;
  generationPending: number;
  particles: number;
  returnedBodies: number;
  returnTransfer: ReturnTransfer | null;
  returnTransfers: ReturnTransfer[];
  returnStats: ReturnStats;
  releaseMs: number;
  releaseColliderMs: number;
  returnMs: number;
  returnColliderMs: number;
  escapedDebrisBodies: number;
  escapedDebrisCells: number;
  spawnedHaufenBodies: number;
  escapedOverWall: number;
  escapedThroughWall: number;
  escapedThroughFloor: number;
  haufenHeightM: number;
  initialCells: number;
  terrainCells: number;
  bodyCells: number;
  particleCells: number;
  directRemovedCellsTotal: number;
  unspawnedCells: number;
  initialMassKg: number;
  terrainMassKg: number;
  bodyMassKg: number;
  particleMassKg: number;
  directRemovedMassKg: number;
  unspawnedMassKg: number;
  impactTerrainCells: number;
  impactBodyCells: number;
  impactBodyFragments: number;
  impactPending: number;
}

export interface TimeScaleSample {
  startAt: number;
  steps: number;
  factor: number;
}

export type WorkerCommand =
  | { type: "start"; wasmUrl: string; terrain: TerrainKind; haufenCount: HaufenCount; workBudgetMs?: number; measure: boolean;
    seed?: number; sphereSchedule?: ScheduledSphere[] }
  | ({ type: "edit" } & EngineEdit);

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
  | { type: "ready"; changes: Changes; coreMemoryBytes?: number }
  | { type: "step"; report: StepReport; endedAt: number; startedAt: number; states: Poses; changes: Changes;
    edits: EditKind[]; timeScale: TimeScaleSample[]; coreMemoryBytes?: number }
  | { type: "error"; message: string };
