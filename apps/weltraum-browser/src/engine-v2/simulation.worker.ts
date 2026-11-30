import { clockMs, plannedMinimumTimeScale, sphereEdit, stepIntervalMs, type Changes, type EditKind, type Poses,
  type StepReport, type TimeScaleSample, type WorkerCommand, type WorkerUpdate } from "./protocol";

import { encodeLagoonTerrain, lagoonDefaultSeed } from "./lagoonTerrain";

interface WasmChanges {
  block_keys(): Int32Array;
  block_bits(): Uint8Array;
  body_ids(): Uint32Array;
  body_origins(): Int32Array;
  body_offsets(): Uint32Array;
  body_cells(): Int32Array;
  removed_ids(): Uint32Array;
  particle_positions(): Float32Array;
  particle_velocities(): Float32Array;
  particle_cell_counts(): Uint32Array;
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
  submit_sphere(x: number, y: number, z: number, radius: number, impulse: number): void;
  submit_structure_blast(): void;
  configure_work(workBudgetMs: number, particleThreshold: number, activeLimit: number): void;
  step(): string;
  bodies(): WasmStates;
  take_changes(): WasmChanges;
}

interface WasmModule {
  default(): Promise<{ memory: WebAssembly.Memory }>;
  World: {
    new (seed: bigint, terrain: number, haufenCount: number): WasmWorld;
    lagoon(seed: bigint, terrain: Uint8Array): WasmWorld;
  };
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
      particlePositions: changes.particle_positions(), particleVelocities: changes.particle_velocities(),
      particleCellCounts: changes.particle_cell_counts(),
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

async function start({ wasmUrl, terrain, haufenCount, workBudgetMs, measure, sphereSchedule,
  seed = lagoonDefaultSeed }: Extract<WorkerCommand, { type: "start" }>) {
  const module: WasmModule = await import(/* @vite-ignore */ wasmUrl);
  const { memory } = await module.default();
  const terrainIds = { sprengplatz: 0, haufen: 1, halle: 2, turm: 3 };
  const world = terrain === "lagune" ? module.World.lagoon(BigInt(seed), encodeLagoonTerrain(seed))
    : new module.World(17845293n, terrainIds[terrain], haufenCount);
  const measureMemory = measure && terrain === "lagune";
  if (workBudgetMs !== undefined) {
    // Retain the kernel defaults for the other two limits when varying only the work budget.
    world.configure_work(workBudgetMs, 8, 150);
  }
  publish({ type: "ready", changes: takeChanges(world), coreMemoryBytes: measureMemory ? memory.buffer.byteLength : undefined });

  let deadline = performance.now() + stepIntervalMs;
  let secondStart = clockMs(), stepsInSecond = 0;
  const scheduledSpheres = measure && terrain === "sprengplatz" ? sphereSchedule ?? [] : [];
  let lastStep = 0;
  let nextSphere = 0;
  function tick() {
    try {
      const now = performance.now();
      if (now < deadline) {
        setTimeout(tick, Math.ceil(deadline - now));
        return;
      }

      const edits: EditKind[] = [];
      const scheduled = scheduledSpheres[nextSphere];
      if (scheduled?.step === lastStep + 1) {
        pendingEdits.push({ type: "edit", kind: "sphere", cell: scheduled.cell });
        nextSphere++;
      }
      for (const edit of pendingEdits.splice(0)) {
        if (edit.kind === "sphere") world.submit_sphere(...edit.cell, sphereEdit.radius, sphereEdit.impulse);
        else if (edit.kind === "structure-blast") world.submit_structure_blast();
        else world.submit(edit.kind === "cut" ? 0 : 1, ...edit.cell);
        edits.push(edit.kind);
      }
      const startedAt = clockMs();
      const result = world.step();
      const endedAt = clockMs();
      const report = JSON.parse(result) as StepReport;
      lastStep = report.step;
      const timeScale: TimeScaleSample[] = [];
      if (measure) {
        while (endedAt >= secondStart + 1000) {
          timeScale.push({ startAt: secondStart, steps: stepsInSecond, factor: stepsInSecond / 60 });
          secondStart += 1000;
          stepsInSecond = 0;
        }
        stepsInSecond++;
      }
      publish({ type: "step", report, startedAt, endedAt, states: readPoses(world), changes: takeChanges(world), edits, timeScale,
        coreMemoryBytes: measureMemory ? memory.buffer.byteLength : undefined });

      // Preserve phase through timer jitter. During overload, drop elapsed slots and yield to the browser.
      const publishedAt = performance.now();
      if (publishedAt >= deadline + stepIntervalMs) {
        const recoveryMs = Math.max(1, publishedAt - now - stepIntervalMs);
        const slowestDeadline = now + stepIntervalMs / plannedMinimumTimeScale;
        deadline = Math.max(publishedAt + 1, Math.min(publishedAt + recoveryMs, slowestDeadline));
      } else {
        deadline += stepIntervalMs;
      }
      setTimeout(tick, Math.max(1, Math.ceil(deadline - publishedAt)));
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
