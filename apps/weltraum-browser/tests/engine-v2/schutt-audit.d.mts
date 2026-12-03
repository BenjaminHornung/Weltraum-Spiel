export function auditMaterials(report: object, initial?: unknown): string[];
export function auditSchuttStep(row: object): string[];
export const quietFields: string[];
export function isSchuttQuiet(report: object): boolean;
type ProjectionTiming = { step: number; coreMs: number; projectionMs: number; coreAndProjectionMs: number };
export function timingSummary(
  rows: { step: number; totalMs: number; physicsMs: number; displayProjectionMs?: number }[],
  frames: { cpuIntervalMs: number | null }[],
): {
  totalMaxMs: number | null;
  ownP999Ms: number | null;
  ownMaxMs: number | null;
  worstSecondMeanMs: number | null;
  worstSecond: { totalMs: number; firstStep: number; lastStep: number } | null;
  frameSamples: number;
  frameP95Ms: number | null;
  frameMaxMs: number | null;
  projectionSamples: number;
  largestProjections: ProjectionTiming[];
  largestCoreAndProjection: ProjectionTiming[];
};
export function stockSummary(row: object): Record<"initial" | "fixed" | "loose" | "bodies" | "flight" |
  "directRemoved" | "unspawned" | "implicitLost", { cells: number; massKg: number }>;
