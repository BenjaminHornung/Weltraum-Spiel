import { afterEach, describe, expect, it, vi } from "vitest";
import { cachedCoreChoice, chooseEngineCore, corePoolRequest, supportsCoreSimd, type CoreProbe } from "../../src/engine-v2/coreSelection";

const urls = { serialUrl: "/simd/hestia_core.js", threadedUrl: "/threaded-simd/hestia_core.js" };

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe("E8 core selection", () => {
  it("uses the serial build without isolation or four logical cores, including forced requests", () => {
    expect(corePoolRequest("6", false, 32)).toEqual({ threads: 0, reason: "unsupported" });
    expect(corePoolRequest(null, true, 3)).toEqual({ threads: 0, reason: "unsupported" });
    expect(corePoolRequest("0", true, 32)).toEqual({ threads: 0, reason: "address" });
    expect(corePoolRequest("1", true, 32)).toEqual({ threads: 1, reason: "address" });
    expect(corePoolRequest("4", true, 32)).toEqual({ threads: 4, reason: "address" });
    expect([4, 6, 8, 32].map(cores => corePoolRequest(null, true, cores).threads)).toEqual([2, 4, 6, 6]);
    expect(supportsCoreSimd()).toBe(true);
  });

  it("reuses a serial result only for the same pair of WASM fingerprints and rechecks on either replacement", () => {
    const probe: CoreProbe = { type: "probe-core", ...urls, threads: 6,
      cached: { serial: "serial-v1", threaded: "thread-v1", winner: 0 } };
    expect(cachedCoreChoice(probe, "serial-v1", "thread-v1")?.winner).toBe(0);
    expect(cachedCoreChoice(probe, "serial-v2", "thread-v1")).toBeUndefined();
    expect(cachedCoreChoice(probe, "serial-v1", "thread-v2")).toBeUndefined();
  });

  it("terminates a stuck probe at 1.5 s and starts with a serial choice", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "performance"] });
    vi.stubGlobal("navigator", { hardwareConcurrency: 8, userAgent: "test" });
    vi.stubGlobal("crossOriginIsolated", true);
    const worker = { postMessage: vi.fn(), terminate: vi.fn() };
    const selection = chooseEngineCore(() => worker as unknown as Worker, urls, true, null);
    await vi.advanceTimersByTimeAsync(1499);
    expect(worker.terminate).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1);
    const { choice } = await selection;
    expect(worker.terminate).toHaveBeenCalledOnce();
    expect(choice).toMatchObject({ threads: 0, reason: "probe-timeout", calibrationMs: 1500 });
  });
});
