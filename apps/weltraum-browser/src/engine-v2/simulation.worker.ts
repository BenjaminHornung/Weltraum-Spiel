import { clockMs, stepIntervalMs, type Changes, type EditKind, type Poses, type StepReport, type WorkerCommand, type WorkerUpdate } from "./protocol";

interface WasmChanges {
  block_keys(): Int32Array;
  block_bits(): Uint8Array;
  body_ids(): Uint32Array;
  body_origins(): Int32Array;
  body_offsets(): Uint32Array;
  body_cells(): Int32Array;
  removed_ids(): Uint32Array;
  free(): void;
}

interface WasmStates {
  ids(): Uint32Array;
  poses(): Float32Array;
  sleeping(): Uint8Array;
  free(): void;
}

interface WasmWorld {
  submit(kind: number, x: number, y: number, z: number): void;
  step(): string;
  bodies(): WasmStates;
  take_changes(): WasmChanges;
}

interface WasmModule {
  default(): Promise<unknown>;
  World: new (seed: bigint, shape: number) => WasmWorld;
}

const worker = self as unknown as {
  onmessage: (event: MessageEvent<WorkerCommand>) => void;
  postMessage: (update: WorkerUpdate, transfer?: ArrayBuffer[]) => void;
};

function takeChanges(world: WasmWorld): Changes {
  const changes = world.take_changes();
  try {
    return {
      blockKeys: changes.block_keys(), blockBits: changes.block_bits(),
      bodyIds: changes.body_ids(), bodyOrigins: changes.body_origins(), bodyOffsets: changes.body_offsets(),
      bodyCells: changes.body_cells(), removedIds: changes.removed_ids(),
    };
  } finally {
    changes.free();
  }
}

function readPoses(world: WasmWorld): Poses {
  const states = world.bodies();
  try {
    return { ids: states.ids(), poses: states.poses(), sleeping: states.sleeping() };
  } finally {
    states.free();
  }
}

function publish(update: Extract<WorkerUpdate, { type: "step" | "ready" }>) {
  const arrays: ArrayBufferView[] = Object.values(update.changes);
  if (update.type === "step") arrays.push(...Object.values(update.states));
  worker.postMessage(update, arrays.map(array => array.buffer as ArrayBuffer));
}

const pendingEdits: Extract<WorkerCommand, { type: "edit" }>[] = [];
const reportError = (error: unknown) =>
  worker.postMessage({ type: "error", message: error instanceof Error ? error.message : String(error) });

async function start({ wasmUrl, shape }: Extract<WorkerCommand, { type: "start" }>) {
  const module: WasmModule = await import(/* @vite-ignore */ wasmUrl);
  await module.default();
  const world = new module.World(17845293n, shape);
  publish({ type: "ready", changes: takeChanges(world) });

  let deadline = performance.now() + stepIntervalMs;
  function tick() {
    try {
      const now = performance.now();
      if (now < deadline) {
        setTimeout(tick, Math.ceil(deadline - now));
        return;
      }

      const edits: EditKind[] = [];
      for (const edit of pendingEdits.splice(0)) {
        world.submit(edit.kind === "cut" ? 0 : 1, ...edit.cell);
        edits.push(edit.kind);
      }
      const startedAt = clockMs();
      const result = world.step();
      const endedAt = clockMs();
      const report = JSON.parse(result) as StepReport;
      publish({ type: "step", report, startedAt, endedAt, states: readPoses(world), changes: takeChanges(world), edits });

      // Keep the phase through ordinary timer jitter. Yield after every step even during an overrun.
      deadline = Math.max(deadline + stepIntervalMs, now);
      setTimeout(tick, Math.max(0, Math.ceil(deadline - performance.now())));
    } catch (error) {
      reportError(error);
    }
  }
  setTimeout(tick, Math.ceil(stepIntervalMs));
}

worker.onmessage = ({ data }) => {
  if (data.type === "edit") pendingEdits.push(data);
  else void start(data).catch(reportError);
};
