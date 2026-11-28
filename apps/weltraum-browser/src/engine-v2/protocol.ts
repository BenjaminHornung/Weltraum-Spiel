export type Cell = [number, number, number];
export type EditKind = "cut" | "grenade";

export const cellMeters = 0.125;
export const blockSize = 16;
export const blockBytes = 512;
export const stepIntervalMs = 1000 / 60;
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
}

export type WorkerCommand =
  | { type: "start"; wasmUrl: string; shape: 0 | 1 }
  | { type: "edit"; kind: EditKind; cell: Cell };

export interface Changes {
  blockKeys: Int32Array;
  blockBits: Uint8Array;
  bodyIds: Uint32Array;
  bodyOrigins: Int32Array;
  bodyOffsets: Uint32Array;
  bodyCells: Int32Array;
  removedIds: Uint32Array;
}

export interface Poses {
  ids: Uint32Array;
  poses: Float32Array;
  sleeping: Uint8Array;
}

export type WorkerUpdate =
  | { type: "ready"; changes: Changes }
  | { type: "step"; report: StepReport; endedAt: number; startedAt: number; states: Poses; changes: Changes; edits: EditKind[] }
  | { type: "error"; message: string };
