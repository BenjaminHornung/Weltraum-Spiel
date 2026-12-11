import type { Changes } from "../protocol";
import type * as Module from "../../../public/engine-v2-umwelt/hestia_umwelt.js";

export type TerrainDelta = Pick<Changes, "blockKeys" | "blockBits" | "materialBlockKeys" |
  "materialBlockOffsets" | "materialBlockValues">;
export type EnvironmentInput =
  | { type: "init"; site: number; seed: number; snapshot?: Uint8Array }
  | { type: "step"; tick: number; changes: TerrainDelta }
  | { type: "save" };

export type EnvironmentReport = {
  type: "report"; tick: number; work: number; pending: number; age: number;
  occupied: number; checksum?: string; elapsedMs: number; auditMs: number;
  water: { volume: number; boundary: number; work: number; pending: number; activeTicks: number; columns: number };
};
export type EnvironmentOutput = (EnvironmentReport & { surfaces?: Uint32Array }) | { type: "error"; message: string }
  | { type: "snapshot"; tick: number; bytes: Uint8Array };

const worker = self as unknown as {
  onmessage: (event: MessageEvent<EnvironmentInput>) => void;
  postMessage: (output: EnvironmentOutput, transfer?: Transferable[]) => void;
};
const emptyKeys = new Int32Array();
const emptyOffsets = new Uint32Array();
const emptyValues = new Uint8Array();
let world: Module.Environment | undefined;
let failed = false;

async function receive(data: EnvironmentInput) {
  if (failed) return;
  if (data.type === "init") {
    if (world) throw Error("Umwelt bereits gestartet");
    const path = new URL("/engine-v2-umwelt/hestia_umwelt.js", location.origin).href;
    const module: typeof Module = await import(/* @vite-ignore */ path);
    await module.default();
    world = new module.Environment(data.site, data.seed);
    if (data.snapshot) world.load(data.snapshot);
    return;
  }
  if (!world) throw Error("Umwelt ohne Startzustand");
  if (data.type === "save") {
    const bytes = world.save();
    worker.postMessage({ type: "snapshot", tick: world.tick()!, bytes }, [bytes.buffer]);
    return;
  }
  const { tick, changes } = data;
  const start = performance.now();
  world.step(tick, changes.blockKeys, changes.blockBits, changes.materialBlockKeys ?? emptyKeys,
    changes.materialBlockOffsets ?? emptyOffsets, changes.materialBlockValues ?? emptyValues);
  const surfaces = world.surfaces(tick === 0);
  // 512² × 128 × 16,711,680 fits exactly in a JavaScript safe integer.
  const water = { volume: Number(world.water_volume()), boundary: Number(world.water_boundary()),
    work: world.water_work(), pending: world.water_pending(), activeTicks: world.water_active_ticks(), columns: surfaces.length / 5 };
  if (!Number.isSafeInteger(water.volume) || !Number.isSafeInteger(water.boundary)) throw Error("Wasserkonto zu groß");
  const end = performance.now();
  const checksum = tick % 600 === 0 ? world.checksum().toString(16).padStart(16,"0") : undefined;
  worker.postMessage({ type:"report", tick, work:world.work(), pending:world.pending(), age:world.age(),
    occupied:world.occupied(), water, surfaces: surfaces.length ? surfaces : undefined,
    checksum, elapsedMs:end-start, auditMs:performance.now()-end }, surfaces.length ? [surfaces.buffer] : []);
}

// Preserve the order of arrivals during asynchronous WASM compilation as well.
let previous = Promise.resolve();
worker.onmessage = ({ data }) => {
  previous = previous.then(() => receive(data)).catch(error => {
    failed = true;
    worker.postMessage({type:"error", message:String(error)});
  });
};
