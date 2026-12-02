export type CoreThreads = 0 | 1 | 2 | 4 | 6;
type PoolSize = Exclude<CoreThreads, 0>;
export type CoreReason = "address" | "unsupported" | "cached" | "calibrated" | "probe-timeout" | "probe-failed" | "pool-failed";

export interface CoreChoice {
  simd: boolean;
  requested: string | null;
  threads: CoreThreads;
  reason: CoreReason;
  calibrationMs?: number;
  poolInitMs?: number;
  constructionTimings?: WorldConstructionTimings;
  fallbackError?: string;
}

export interface WorldConstructionTimings {
  coreTotalMs: number;
  workerLoadCallsMs?: number;
  workerPeakLoadCallMs?: number;
  inputPreparationMs?: number;
  inputPreparationPeakSliceMs?: number;
  inputPreparationSliceCount?: number;
  structurePreparationMs?: number;
  standingValidationMs?: number;
  settlementPreparationMs?: number;
  colliderPreparationMs?: number;
  initialPhysicsMs?: number;
  sliceCount?: number;
  peakSliceWorkUnits?: number;
  peakSliceMs?: number;
}

interface CachedCore {
  serial: string;
  threaded: string;
  winner: 0 | PoolSize;
}

export interface CoreProbe {
  type: "probe-core";
  serialUrl: string;
  threadedUrl: string;
  threads: PoolSize;
  cached?: CachedCore;
}

export type CoreProbeResult =
  | { type: "core-probe"; reason: "cached" | "calibrated"; value: CachedCore }
  | { type: "core-probe"; reason: "probe-failed" };

const probeLimitMs = 1500;

export function supportsCoreSimd(): boolean {
  // A function returning an i8x16.splat, without instantiating the production module.
  return WebAssembly.validate(Uint8Array.of(
    0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, 10, 8, 1, 6, 0, 65, 0, 253, 15, 11,
  ));
}

export function corePoolRequest(requested: string | null, isolated: boolean, cores: number) {
  if (requested === "0") return { threads: 0 as const, reason: "address" as const };
  if (!isolated || !Number.isSafeInteger(cores) || cores < 4) return { threads: 0 as const, reason: "unsupported" as const };
  if (requested === "1" || requested === "2" || requested === "4" || requested === "6") {
    return { threads: Number(requested) as PoolSize, reason: "address" as const };
  }
  return { threads: (cores >= 8 ? 6 : cores >= 6 ? 4 : 2) as PoolSize, reason: undefined };
}

export function cachedCoreChoice(probe: CoreProbe, serial: string, threaded: string): CachedCore | undefined {
  const cached = probe.cached;
  return cached?.serial === serial && cached.threaded === threaded &&
    (cached.winner === 0 || cached.winner === probe.threads) ? cached : undefined;
}

export async function chooseEngineCore(createWorker: () => Worker, urls: Pick<CoreProbe, "serialUrl" | "threadedUrl">,
  simd: boolean, requested: string | null): Promise<{ choice: CoreChoice; clearCache(): void }> {
  const { threads, reason } = corePoolRequest(requested, globalThis.crossOriginIsolated, navigator.hardwareConcurrency);
  const key = `hestia.core.e8:${simd}:${navigator.hardwareConcurrency}:${navigator.userAgent}`;
  const clearCache = () => {
    try { localStorage.removeItem(key); } catch { /* Storage is optional. */ }
  };
  if (reason) return { choice: { simd, requested, threads, reason }, clearCache };
  let cached: CachedCore | undefined;
  try { cached = JSON.parse(localStorage.getItem(key) ?? "null") ?? undefined; } catch { /* Probe on cache miss. */ }
  const started = performance.now();
  const outcome = await new Promise<CoreProbeResult | { type: "core-probe"; reason: "probe-timeout" }>(resolve => {
    let worker: Worker | undefined;
    const finish = (result: CoreProbeResult | { type: "core-probe"; reason: "probe-timeout" }) => {
      clearTimeout(timer);
      worker?.terminate();
      resolve(result);
    };
    const timer = setTimeout(() => finish({ type: "core-probe", reason: "probe-timeout" }), probeLimitMs);
    try {
      worker = createWorker();
      worker.onmessage = ({ data }: MessageEvent<CoreProbeResult>) => {
        if (data.type !== "core-probe") return;
        finish(performance.now() - started <= probeLimitMs ? data : { type: "core-probe", reason: "probe-timeout" });
      };
      worker.onerror = () => finish({ type: "core-probe", reason: "probe-failed" });
      worker.postMessage({ type: "probe-core", ...urls, threads, cached } satisfies CoreProbe);
    } catch {
      finish({ type: "core-probe", reason: "probe-failed" });
    }
  });
  const calibrationMs = performance.now() - started;
  if ("value" in outcome) {
    try { localStorage.setItem(key, JSON.stringify(outcome.value)); } catch { /* Continue without cache. */ }
  }
  return { choice: { simd, requested, threads: "value" in outcome ? outcome.value.winner : 0,
    reason: outcome.reason, calibrationMs: outcome.reason === "cached" ? undefined : calibrationMs }, clearCache };
}
