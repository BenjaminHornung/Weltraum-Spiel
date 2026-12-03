import type { ReferenceSceneKind } from "./referenceScenes";
import type { TerrainSiteId } from "./terrains/sites";
import type { CoreChoice } from "./coreSelection";

export type Cell = [number, number, number];
export interface ImplicitLoss {
  reason: "belowFloor" | "outsideWorldSide";
  bodyId: number;
  positionM: [number, number, number];
  materialId: number;
  cellCount: number;
  massKg: number;
}

export type TerrainEdit = { kind: "cut" | "grenade" | "sphere"; cell: Cell };
export type EngineEdit = TerrainEdit | { kind: "structure-blast" } | { kind: "house-wall-hole" }
  | { kind: "remove-support"; index: number };
export type EditKind = EngineEdit["kind"];
export type StructureKind = "halle" | "turm" | "haus" | "platte" | ReferenceSceneKind;
export type TerrainKind = "sprengplatz" | "haufen" | "stadtblock" | TerrainSiteId | StructureKind;
export type HaufenCount = 200 | 400 | 800;

export type ScheduledEdit = EngineEdit & { step: number };

export interface ReturnTransfer {
  bodyId: number;
  beforeCells: number;
  terrainCells: number;
  particleCells: number;
  removedCells: number;
  beforeMassKg: number;
  terrainMassKg: number;
  particleMassKg: number;
  removedMassKg: number;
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

export interface WorkMeasure {
  units: number;
  ms: number;
}

export interface WorkByKind {
  edit: WorkMeasure;
  stability: WorkMeasure;
  connectivity: WorkMeasure;
  searchSetup: WorkMeasure;
  bodyPlanning: WorkMeasure;
  bodyFormation: WorkMeasure;
  release: WorkMeasure;
  colliderBuild: WorkMeasure;
  retirement: WorkMeasure;
  impactFracture: WorkMeasure;
  loose: WorkMeasure;
}

interface MaterialQuantity {
  cells: number;
  massKg: number;
}

interface MaterialBalanceRow {
  materialId: number;
  initial: MaterialQuantity;
  fixed: MaterialQuantity;
  loose: MaterialQuantity;
  bodies: MaterialQuantity;
  flight: MaterialQuantity;
  directRemoved: MaterialQuantity;
  unspawned: MaterialQuantity;
  implicitLost: MaterialQuantity;
}

export interface StepReport {
  step: number;
  totalMs: number;
  phaseTimings?: Record<string, number>;
  displayProjectionMs?: number;
  generateMs: number;
  applyMs: number;
  connectivityMs: number;
  connectivityLabelOperations?: number;
  connectivityOrderOperations?: number;
  connectivitySeamOperations?: number;
  enqueueMemberVisits?: number;
  enqueueGeometryVisits?: number;
  enqueueOrderVisits?: number;
  enqueueDistanceVisits?: number;
  formationMs: number;
  rapierTransferMs: number;
  physicsMs: number;
  maxTerrainPenetrationM: number;
  workUnits: number;
  workByKind?: WorkByKind;
  unclassifiedWorkUnits?: number;
  workBudgetUnits: number;
  workAvailableUnits: number;
  editsOffered: number;
  editsAccepted: number;
  editsWaiting: number;
  editsInProgress: number;
  oldestEditWaitSteps: number;
  editWorkUnits: number;
  oldestPlanWaitSteps: number;
  completedPlanAgeSteps: number;
  oldestDetachedWaitSteps: number;
  detachedWaitingCells: number;
  detachedWaitingParts: number;
  detachedWaitingCountsExact: boolean;
  oldestBodyImpactWaitSteps: number;
  bodyPlanWorkUnits: number;
  returnWorkUnits: number;
  returnColliderWorkUnits: number;
  returnColliderOperations: number;
  returnColliderFullOperations: number;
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
  looseCells: number;
  looseActiveCells: number;
  flightPackets: number;
  depositedCellsTotal: number;
  looseWorkUnits: number;
  looseColliderTileChanges?: number;
  looseSleepingBodiesWoken?: number;
  looseAwakeSleepTimersReset?: number;
  emergencyDeposits?: { cell: [number, number, number]; materialId: number; cellCount: number }[];
  depositSearchesStarted?: number;
  depositSearchesDiscarded?: number;
  depositDiscardedWorkUnits?: number;
  retirementPreparationsStarted?: number;
  retirementPreparationsDiscarded?: number;
  retirementDiscardsByReason?: {
    terrain: number; rubble: number; landingSurface: number; neighborMovedOrWoken: number; other: number;
  };
  retirementDiscardedWorkUnits?: number;
  retirementBatchAgeSteps?: number;
  retirementValidationMs?: number;
  maxSleepingBodyAgeSteps?: number;
  oldestPacketWaitSteps: number;
  completedPacketAgeSteps: number;
  looseHistoryPending: boolean;
  bodyCells: number;
  /** Prepared fragments awaiting publication, included in bodyCells. */
  pendingImpactCells: number;
  particleCells: number;
  directRemovedCellsTotal: number;
  implicitLostCellsTotal: number;
  implicitLosses: ImplicitLoss[];
  unspawnedCells: number;
  initialMassKg: number;
  terrainMassKg: number;
  looseMassKg: number;
  bodyMassKg: number;
  /** Prepared fragment mass awaiting publication, included in bodyMassKg. */
  pendingImpactMassKg: number;
  particleMassKg: number;
  directRemovedMassKg: number;
  implicitLostMassKg: number;
  unspawnedMassKg: number;
  materialBalance: MaterialBalanceRow[];
  impactTerrainCells: number;
  impactBodyCells: number;
  impactBodyFragments: number;
  impactPending: number;
  fragmentCellsTotal: number;
  fragmentParticleCellsTotal: number;
  stabilityReleasedCells: number;
  stateHash?: string;
  towerTiltDegrees?: number;
  plateHeightM?: number;
  restPoseDelta?: RestPoseDelta;
  quietAwakeBodies?: number;
  maxQuietPoseDeltaMmPerSecond?: number;
  maxPoseDeltaMmPerSecond?: number;
  changedTerrainBlocks?: number;
  unchangedDirtyBlocksSuppressed?: number;
}

export interface RestPoseDelta {
  comparedBodies: number;
  membershipChanges: number;
  translationMm: number;
  rotationDegrees: number;
}

export interface TimeScaleSample {
  startAt: number;
  steps: number;
  factor: number;
}

export type WorkerCommand =
  // Legacy start callers may send workBudgetMs. The worker uses the kernel's work units.
  | { type: "start"; wasmUrl: string; terrain: TerrainKind; haufenCount: HaufenCount; workBudgetMs?: number; measure: boolean;
    seed?: number; scheduledEdits?: ScheduledEdit[]; stateHashStep?: number; manualSteps?: boolean; core?: CoreChoice }
  | { type: "advance-step" }
  | { type: "observe-rest" }
  | ({ type: "edit" } & EngineEdit);

export interface Changes {
  materialBlockKeys?: Int32Array;
  materialBlockOffsets?: Uint32Array;
  materialBlockValues?: Uint8Array;
  bodyMaterials?: Uint8Array;
  blockKeys: Int32Array;
  blockBits: Uint8Array;
  bodyIds: Uint32Array;
  bodyOrigins: Int32Array;
  bodyOffsets: Uint32Array;
  bodyCells: Int32Array;
  removedIds: Uint32Array;
  /** Current core flight packets. An empty snapshot clears the particle layer. */
  particlePositions: Float32Array;
  particleCellCounts: Uint32Array;
  particleMaterialIds: Uint8Array;
  particlePaletteIds?: Uint8Array;
}

export interface Poses {
  ids: Uint32Array;
  poses: Float32Array;
  sleeping: Uint8Array;
}

export type WorkerUpdate =
  | { type: "ready"; changes: Changes; coreMemoryBytes?: number; core?: CoreChoice }
  | { type: "step"; report: StepReport; endedAt: number; startedAt: number; states: Poses; changes: Changes;
    edits: EditKind[]; timeScale: TimeScaleSample[]; coreMemoryBytes?: number }
  | { type: "error"; message: string; coreStart?: true };
