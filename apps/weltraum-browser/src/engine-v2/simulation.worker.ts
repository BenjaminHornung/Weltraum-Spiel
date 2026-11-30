import { clockMs, plannedMinimumTimeScale, sphereEdit, stepIntervalMs, type Changes, type EditKind, type Poses, type RestPoseDelta,
  type StepReport, type TimeScaleSample, type WorkerCommand, type WorkerUpdate } from "./protocol";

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
  submit_house_wall_hole(): void;
  state_hash(): string;
  step(): string;
  bodies(): WasmStates;
  take_changes(): WasmChanges;
}

interface WasmModule {
  default(): Promise<unknown>;
  World: new (seed: bigint, terrain: number, haufenCount: number) => WasmWorld;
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

function compareRestPoses(previous: Pick<Poses, "ids" | "poses">, current: Poses): RestPoseDelta {
  const previousOffsets = new Map<number, number>();
  previous.ids.forEach((id, index) => previousOffsets.set(id, index * 7));
  let comparedBodies = 0, translationMm = 0, rotationDegrees = 0;
  current.ids.forEach((id, index) => {
    const offset = previousOffsets.get(id);
    if (offset === undefined) return;
    const at = index * 7;
    const a = current.poses, b = previous.poses;
    comparedBodies++;
    translationMm = Math.max(translationMm, 1000 * Math.hypot(a[at] - b[offset], a[at + 1] - b[offset + 1], a[at + 2] - b[offset + 2]));
    const difference = Math.hypot(a[at + 3] - b[offset + 3], a[at + 4] - b[offset + 4],
      a[at + 5] - b[offset + 5], a[at + 6] - b[offset + 6]);
    const opposite = Math.hypot(a[at + 3] + b[offset + 3], a[at + 4] + b[offset + 4],
      a[at + 5] + b[offset + 5], a[at + 6] + b[offset + 6]);
    // q and -q represent the same rotation. Chord distance also preserves small changes.
    const degrees = 4 * Math.asin(Math.min(1, Math.min(difference, opposite) / 2)) * 180 / Math.PI;
    rotationDegrees = Math.max(rotationDegrees, degrees);
  });
  return { comparedBodies, membershipChanges: current.ids.length + previous.ids.length - 2 * comparedBodies,
    translationMm, rotationDegrees };
}

function publish(update: Extract<WorkerUpdate, { type: "step" | "ready" }>) {
  const arrays: ArrayBufferView[] = Object.values(update.changes);
  if (update.type === "step") arrays.push(...Object.values(update.states));
  worker.postMessage(update, arrays.map(array => array.buffer as ArrayBuffer));
}

const pendingEdits: Extract<WorkerCommand, { type: "edit" }>[] = [];
let observeRestPoses = false;
const reportError = (error: unknown) =>
  worker.postMessage({ type: "error", message: error instanceof Error ? error.message : String(error) });

async function start({ wasmUrl, terrain, haufenCount, measure, scheduledEdits, stateHashStep }: Extract<WorkerCommand, { type: "start" }>) {
  const module: WasmModule = await import(/* @vite-ignore */ wasmUrl);
  await module.default();
  const terrainId = { sprengplatz: 0, haufen: 1, halle: 2, turm: 3, haus: 4, platte: 5 }[terrain];
  const world = new module.World(17845293n, terrainId, haufenCount);
  publish({ type: "ready", changes: takeChanges(world) });

  let deadline = performance.now() + stepIntervalMs;
  let secondStart = clockMs(), stepsInSecond = 0;
  const schedule = measure ? scheduledEdits ?? [] : [];
  let lastStep = 0;
  let nextEdit = 0;
  let previousRestPoses: Pick<Poses, "ids" | "poses"> | undefined;
  function tick() {
    try {
      const now = performance.now();
      if (now < deadline) {
        setTimeout(tick, Math.ceil(deadline - now));
        return;
      }

      const edits: EditKind[] = [];
      while (schedule[nextEdit]?.step === lastStep + 1) {
        pendingEdits.push({ type: "edit", ...schedule[nextEdit] });
        nextEdit++;
      }
      for (const edit of pendingEdits.splice(0)) {
        if (edit.kind === "sphere") world.submit_sphere(...edit.cell, sphereEdit.radius, sphereEdit.impulse);
        else if (edit.kind === "structure-blast") world.submit_structure_blast();
        else if (edit.kind === "house-wall-hole") world.submit_house_wall_hole();
        else world.submit(edit.kind === "cut" ? 0 : 1, ...edit.cell);
        edits.push(edit.kind);
      }
      const startedAt = clockMs();
      const result = world.step();
      const endedAt = clockMs();
      const report = JSON.parse(result) as StepReport;
      lastStep = report.step;
      if (measure && lastStep === stateHashStep) report.stateHash = world.state_hash();
      const timeScale: TimeScaleSample[] = [];
      if (measure) {
        while (endedAt >= secondStart + 1000) {
          timeScale.push({ startAt: secondStart, steps: stepsInSecond, factor: stepsInSecond / 60 });
          secondStart += 1000;
          stepsInSecond = 0;
        }
        stepsInSecond++;
      }
      const states = readPoses(world);
      if (measure && terrain === "platte" && states.ids.length === 1) report.plateHeightM = states.poses[1];
      if (measure && observeRestPoses) {
        if (previousRestPoses) report.restPoseDelta = compareRestPoses(previousRestPoses, states);
        // The live arrays are transferred to the main thread below.
        previousRestPoses = { ids: states.ids.slice(), poses: states.poses.slice() };
      }
      if (measure && terrain === "turm" && states.ids.length === 1) {
        const x = states.poses[3], z = states.poses[5];
        // In the packed quaternion, X and Z determine how far the local Y axis tilts from up.
        const upright = 1 - 2 * (x * x + z * z);
        report.towerTiltDegrees = Math.acos(Math.max(-1, Math.min(1, upright))) * 180 / Math.PI;
      }
      publish({ type: "step", report, startedAt, endedAt, states, changes: takeChanges(world), edits, timeScale });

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
  else if (data.type === "observe-rest") observeRestPoses = true;
  else void start(data).catch(reportError);
};
