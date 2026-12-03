import { clockMs, plannedMinimumTimeScale, sphereEdit, stepIntervalMs, type Changes, type EditKind, type Poses, type RestPoseDelta,
  type Cell, type HaufenCount, type ScheduledEdit, type StepReport, type TerrainKind,
  type TimeScaleSample, type WorkerCommand, type WorkerUpdate } from "./protocol";
import { encodeTerrainForProfile } from "./lagoonTerrain";
import { isTerrainSite, terrainSite } from "./terrains/sites";
import { siteProfile } from "./terrains/siteProfile";
import { coreMaterialColumns, loadTerrainProfileAssets } from "./terrains/terrainProfile";
import { isReferenceScene, referenceScenes } from "./referenceScenes";
import cityCatalog from "./city/city-block.json" with { type: "json" };
import { cachedCoreChoice, type CoreProbe, type CoreProbeResult, type CoreThreads, type WorldConstructionTimings } from "./coreSelection";

interface WorkLimits {
  workBudgetMs: number;
  particleThreshold: number;
  activeLimit: number;
}

type RecordedEdit = ScheduledEdit & { radius?: number; impulse?: number };

export interface EngineReplay {
  format: "hestia-replay/1";
  seed: string;
  terrain: TerrainKind;
  terrainId: number;
  haufenCount: HaufenCount;
  sceneVersion: string;
  materialVersion: string;
  workLimits: WorkLimits;
  wasmSha256: string;
  simd?: boolean;
  threads?: CoreThreads;
  commands: RecordedEdit[];
  endStep: number;
  stateHash: string;
}

type Start = Extract<WorkerCommand, { type: "start" }> & { replay?: EngineReplay; recordReplay?: boolean };
type Inbound = WorkerCommand | Start | CoreProbe | { type: "capture-replay" };

interface WasmChanges {
  material_block_keys(): Int32Array;
  material_block_offsets(): Uint32Array;
  material_block_values(): Uint8Array;
  body_materials(): Uint8Array;
  block_keys(): Int32Array;
  block_bits(): Uint8Array;
  body_ids(): Uint32Array;
  body_origins(): Int32Array;
  body_offsets(): Uint32Array;
  body_cells(): Int32Array;
  removed_ids(): Uint32Array;
  particle_positions(): Float32Array;
  particle_cell_counts(): Uint32Array;
  particle_material_ids(): Uint8Array;
  free(): void;
}

interface WasmStates {
  ids(): Uint32Array;
  poses(): Float32Array;
  sleeping(): Uint8Array;
  free(): void;
}

interface WasmWorld {
  free(): void;
  submit(kind: number, x: number, y: number, z: number): void;
  submit_sphere(x: number, y: number, z: number, radius: number, impulse: number): void;
  submit_structure_blast(): void;
  submit_house_wall_hole(): void;
  submit_support_group(index: number): void;
  state_hash(): string;
  work_limits(): string;
  scene_version(): string;
  material_version(): string;
  configure_work(budgetMs: number, threshold: number, limit: number): void;
  construction_timings?(): string;
  step(): string;
  bodies(): WasmStates;
  take_changes(): WasmChanges;
  take_display_changes(includeMaterialBlocks: boolean): WasmChanges;
  take_render_changes(includeMaterialBlocks: boolean): WasmChanges;
}

interface WasmWorldLoader {
  free(): void;
  advance(units: number): boolean;
  finish(): WasmWorld;
}

interface WasmModule {
  default(options?: { module_or_path: ArrayBuffer }): Promise<{ memory: WebAssembly.Memory }>;
  initThreadPool?(count: number): Promise<void>;
  WorldLoader?: {
    builtin(seed: bigint, terrain: number, haufenCount: number): WasmWorldLoader;
    heightfield(seed: bigint, terrain: Uint8Array, material: number): WasmWorldLoader;
    material_columns(seed: bigint, offsets: Uint32Array, runs: Uint32Array, palette: Uint8Array): WasmWorldLoader;
    voxel_scene(seed: bigint, bytes: Uint8Array): WasmWorldLoader;
  };
  World: {
    new (seed: bigint, terrain: number, haufenCount: number): WasmWorld;
    heightfield(seed: bigint, terrain: Uint8Array, material: number): WasmWorld;
    material_id(name: string): number;
    material_columns(seed: bigint, offsets: Uint32Array, runs: Uint32Array, palette: Uint8Array): WasmWorld;
    voxel_scene(seed: bigint, bytes: Uint8Array): WasmWorld;
  };
}

const loadSliceUnits = 768;

async function advanceWorldLoader(
  loader: WasmWorldLoader,
  call: <T>(run: () => T) => T,
): Promise<WasmWorld> {
  const channel = new MessageChannel();
  try {
    while (!call(() => loader.advance(loadSliceUnits))) {
      await new Promise<void>(resolve => {
        channel.port1.onmessage = () => resolve();
        channel.port2.postMessage(null);
      });
    }
  } catch (error) {
    loader.free();
    throw error;
  } finally {
    channel.port1.close();
    channel.port2.close();
  }
  return call(() => loader.finish());
}

const worker = self as unknown as {
  onmessage: (event: MessageEvent<Inbound>) => void;
  postMessage: (update: WorkerUpdate | CoreProbeResult, transfer?: ArrayBuffer[]) => void;
};

function takeChanges(world: WasmWorld, terrain: TerrainKind, sourceIds?: Uint8Array): Changes {
  const changes = terrain === "halle" || terrain === "stadtblock"
    ? world.take_render_changes(sourceIds !== undefined)
    : world.take_display_changes(sourceIds !== undefined);
  try {
    const materialChanges: Partial<Changes> = {};
    const particleMaterialIds = changes.particle_material_ids();
    if (sourceIds) {
      const translate = (ids: Uint8Array) => {
        for (let i = 0; i < ids.length; i++) {
          const source = sourceIds[ids[i]];
          if (source === 255) throw new Error(`Unmapped engine material ${ids[i]}`);
          ids[i] = source;
        }
        return ids;
      };
      const keys = changes.material_block_keys();
      if (keys.length) {
        materialChanges.materialBlockKeys = keys;
        materialChanges.materialBlockOffsets = changes.material_block_offsets();
        materialChanges.materialBlockValues = translate(changes.material_block_values());
      }
      const bodies = changes.body_materials();
      if (bodies.length) materialChanges.bodyMaterials = translate(bodies);
      if (particleMaterialIds.length) materialChanges.particlePaletteIds = translate(particleMaterialIds.slice());
    }
    return {
      ...materialChanges,
      blockKeys: changes.block_keys(), blockBits: changes.block_bits(),
      bodyIds: changes.body_ids(), bodyOrigins: changes.body_origins(), bodyOffsets: changes.body_offsets(),
      bodyCells: changes.body_cells(), removedIds: changes.removed_ids(),
      particlePositions: changes.particle_positions(),
      particleCellCounts: changes.particle_cell_counts(),
      particleMaterialIds,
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
let advanceStep: (() => void) | undefined;
let captureReplay = false;
const reportError = (error: unknown) =>
  worker.postMessage({ type: "error", message: error instanceof Error ? error.message : String(error) });

async function fetchWasm(url: string) {
  const response = await fetch(new URL("hestia_core_bg.wasm", url), { cache: "no-cache" });
  if (!response.ok) throw new Error(`WASM fetch failed: HTTP ${response.status}`);
  const bytes = await response.arrayBuffer();
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
  const hash = Array.from(digest, byte => byte.toString(16).padStart(2, "0")).join("");
  return { bytes, hash };
}

async function loadCore(url: string, threads: CoreThreads, bytes?: ArrayBuffer) {
  const initialize = async () => {
    const module: WasmModule = await import(/* @vite-ignore */ url);
    const { memory } = await module.default(bytes ? { module_or_path: bytes } : undefined);
    let poolInitMs: number | undefined;
    if (threads) {
      if (!module.initThreadPool) throw new Error("Missing WASM thread pool export");
      const started = performance.now();
      await module.initThreadPool(threads);
      poolInitMs = performance.now() - started;
    }
    return { module, memory, poolInitMs };
  };
  if (!threads) return initialize();
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    return await Promise.race([initialize(), new Promise<never>((_, reject) => {
      timer = setTimeout(() => reject(new Error("WASM thread startup timed out")), 1500);
    })]);
  } finally {
    clearTimeout(timer);
  }
}

function timeCore(module: WasmModule) {
  const world = new module.World(17845293n, 2, 200);
  try {
    world.take_changes().free();
    for (let i = 0; i < 12; i++) world.submit_sphere(28 + 9 * i, 37, 22, 5, 2);
    let total = 0;
    for (let step = 0; step < 48; step++) {
      total += (JSON.parse(world.step()) as StepReport).totalMs;
      world.take_changes().free();
    }
    return total;
  } finally {
    world.free();
  }
}

async function probeCore(probe: CoreProbe): Promise<CoreProbeResult> {
  try {
    const [serial, threaded] = await Promise.all([fetchWasm(probe.serialUrl), fetchWasm(probe.threadedUrl)]);
    const cached = cachedCoreChoice(probe, serial.hash, threaded.hash);
    if (cached) return { type: "core-probe", reason: "cached", value: cached };
    const a = await loadCore(probe.serialUrl, 0, serial.bytes);
    const b = await loadCore(probe.threadedUrl, probe.threads, threaded.bytes);
    const aMs = timeCore(a.module), bMs = timeCore(b.module);
    const winner = aMs > 0 && bMs > 0 && bMs < aMs ? probe.threads : 0;
    return { type: "core-probe", reason: "calibrated", value: { serial: serial.hash, threaded: threaded.hash, winner } };
  } catch {
    return { type: "core-probe", reason: "probe-failed" };
  }
}

function submit(world: WasmWorld, edit: RecordedEdit): RecordedEdit {
  const { step, kind } = edit;
  if (kind === "structure-blast") {
    world.submit_structure_blast();
    return { step, kind };
  }
  if (kind === "house-wall-hole") {
    world.submit_house_wall_hole();
    return { step, kind };
  }
  if (kind === "remove-support") {
    world.submit_support_group(edit.index);
    return { step, kind, index: edit.index };
  }
  const cell: Cell = [...edit.cell];
  if (kind === "sphere") {
    const radius = edit.radius ?? sphereEdit.radius;
    const impulse = edit.impulse ?? sphereEdit.impulse;
    world.submit_sphere(...cell, radius, impulse);
    return { step, kind, cell, radius, impulse };
  }
  if (kind !== "cut" && kind !== "grenade") throw new Error("Unknown replay edit");
  world.submit(kind === "cut" ? 0 : 1, ...cell);
  return { step, kind, cell };
}

async function start(command: Start) {
  const { wasmUrl, measure, scheduledEdits, replay } = command;
  const simd = command.core?.simd ?? !/\/(?:threaded-)?scalar\/hestia_core\.js$/.test(new URL(wasmUrl).pathname);
  const threads = command.core?.threads ?? 0;
  const stateHashStep = replay?.endStep ?? command.stateHashStep;
  const recording = stateHashStep !== undefined || command.recordReplay === true;
  const terrain = replay?.terrain ?? command.terrain;
  const haufenCount = replay?.haufenCount ?? command.haufenCount;
  const site = isTerrainSite(terrain) ? terrainSite(terrain) : undefined;
  const seed = replay?.seed ?? (site ? String(command.seed ?? site.defaultSeed) : "17845293");
  let wasmSha256 = "";
  let wasmBytes: ArrayBuffer | undefined;
  if (recording) {
    const wasm = await fetchWasm(wasmUrl);
    wasmBytes = wasm.bytes;
    wasmSha256 = wasm.hash;
    if (replay && (replay.format !== "hestia-replay/1" || replay.wasmSha256 !== wasmSha256
      || (replay.simd !== undefined && replay.simd !== simd))) {
      throw new Error("Replay format, SIMD or WASM SHA-256 mismatch");
    }
  }
  let loaded: Awaited<ReturnType<typeof loadCore>>;
  try {
    loaded = await loadCore(wasmUrl, threads, wasmBytes);
  } catch (error) {
    worker.postMessage({ type: "error", coreStart: true, message: error instanceof Error ? error.message : String(error) });
    return;
  }
  const { module, memory, poolInitMs } = loaded;
  const measureMemory = measure;
  const manualSteps = command.manualSteps && !replay;
  const terrainId = isTerrainSite(terrain) ? 0 : isReferenceScene(terrain) ? referenceScenes[terrain].terrainId :
    { sprengplatz: 0, haufen: 1, stadtblock: 0, halle: 2, turm: 3, haus: 4, platte: 5 }[terrain];
  if (replay && terrainId !== replay.terrainId) throw new Error("Replay terrain ID mismatch");
  let world: WasmWorld;
  let constructionTimings: WorldConstructionTimings | undefined;
  const Loader = module.WorldLoader;
  async function construct(
    createLegacy: () => WasmWorld,
    createLoader: (type: NonNullable<WasmModule["WorldLoader"]>) => WasmWorldLoader,
  ): Promise<WasmWorld> {
    const started = measure ? performance.now() : 0;
    let workerLoadCallsMs = 0;
    let workerPeakLoadCallMs = 0;
    const call = <T>(run: () => T): T => {
      if (!measure) return run();
      const entered = performance.now();
      const value = run();
      const elapsed = performance.now() - entered;
      workerLoadCallsMs += elapsed;
      workerPeakLoadCallMs = Math.max(workerPeakLoadCallMs, elapsed);
      return value;
    };
    const result = Loader ? await advanceWorldLoader(call(() => createLoader(Loader)), call) : call(createLegacy);
    if (measure) {
      const coreTotalMs = performance.now() - started;
      const phases = result.construction_timings ? JSON.parse(result.construction_timings()) : {};
      constructionTimings = { ...phases, coreTotalMs, workerLoadCallsMs, workerPeakLoadCallMs };
    }
    return result;
  }
  let sourceIds: Uint8Array | undefined;
  if (site) {
    const profile = siteProfile(site);
    await loadTerrainProfileAssets(profile);
    if (profile.kind === "material-blocks") {
      const { offsets, runs } = coreMaterialColumns(profile);
      const palette = new Uint8Array(Math.max(...profile.solidIds) + 1);
      sourceIds = new Uint8Array(256).fill(255);
      sourceIds[0] = 0;
      for (const id of profile.solidIds) {
        const name = site.ground.blockMaterialNames?.[id];
        if (!name) throw new Error(`Missing material for block ID ${id}`);
        palette[id] = module.World.material_id(name);
        if (sourceIds[palette[id]] !== 255) throw new Error(`Ambiguous core material ${name}`);
        sourceIds[palette[id]] = id;
      }
      world = await construct(
        () => module.World.material_columns(BigInt(seed), offsets, runs, palette),
        type => type.material_columns(BigInt(seed), offsets, runs, palette),
      );
    } else {
      const id = module.World.material_id(site.ground.material);
      const terrainHeights = encodeTerrainForProfile(Number(seed), profile);
      world = await construct(
        () => module.World.heightfield(BigInt(seed), terrainHeights, id),
        type => type.heightfield(BigInt(seed), terrainHeights, id),
      );
    }
  } else if (terrain === "stadtblock") {
    // The city file is loaded with the unchanged standing rule; only its floor group is ground.
    const response = await fetch(new URL("./city/city-block.bin", import.meta.url));
    if (!response.ok) throw new Error(`Stadtblock: HTTP ${response.status}`);
    const bytes = new Uint8Array(await response.arrayBuffer());
    world = await construct(
      () => module.World.voxel_scene(BigInt(seed), bytes),
      type => type.voxel_scene(BigInt(seed), bytes),
    );
    // The renderer colours by city palette ID. "Erde" is stone in the core.
    sourceIds = new Uint8Array(256).fill(255);
    sourceIds[0] = 0;
    for (const { id, name } of cityCatalog.materials) {
      const core = module.World.material_id(name === "Erde" ? "stone" : name);
      if (sourceIds[core] !== 255) throw new Error(`Ambiguous core material ${name}`);
      sourceIds[core] = id;
    }
  } else {
    world = await construct(
      () => new module.World(BigInt(seed), terrainId, haufenCount),
      type => type.builtin(BigInt(seed), terrainId, haufenCount),
    );
  }
  if (replay) {
    if (world.scene_version() !== replay.sceneVersion || world.material_version() !== replay.materialVersion) {
      throw new Error("Replay scene or material version mismatch");
    }
    const limits = replay.workLimits;
    world.configure_work(limits.workBudgetMs, limits.particleThreshold, limits.activeLimit);
    let previousStep = 1;
    for (const edit of replay.commands) {
      if (!Number.isSafeInteger(edit.step) || edit.step < previousStep || edit.step > replay.endStep) {
        throw new Error("Replay command steps must be ordered and within the recording");
      }
      if (edit.kind === "sphere" && (edit.radius === undefined || edit.impulse === undefined)) {
        throw new Error("Replay sphere requires radius and impulse");
      }
      previousStep = edit.step;
    }
  }
  if (stateHashStep !== undefined && (!Number.isSafeInteger(stateHashStep) || stateHashStep < 1)) {
    throw new Error("Invalid replay end step");
  }
  const commands: RecordedEdit[] = [];
  publish({ type: "ready", changes: takeChanges(world, terrain, sourceIds), coreMemoryBytes: measureMemory ? memory.buffer.byteLength : undefined,
    core: command.core && { ...command.core, poolInitMs, constructionTimings } });

  let deadline = performance.now() + stepIntervalMs;
  let secondStart = clockMs(), stepsInSecond = 0;
  const schedule: RecordedEdit[] = replay?.commands ?? (measure ? scheduledEdits ?? [] : []);
  let lastStep = 0;
  let nextEdit = 0;
  const playback = replay ? new MessageChannel() : undefined;
  if (playback) playback.port1.onmessage = tick;
  let previousRestPoses: Pick<Poses, "ids" | "poses"> | undefined;
  function tick() {
    try {
      const now = performance.now();
      if (!replay && !advanceStep && now < deadline) {
        setTimeout(tick, Math.ceil(deadline - now));
        return;
      }

      const edits: EditKind[] = [];
      if (replay && pendingEdits.length) throw new Error("Unexpected live edit during replay");
      const inputs: RecordedEdit[] = pendingEdits.splice(0).map(edit => ({ ...edit, step: lastStep + 1 }));
      while (schedule[nextEdit]?.step === lastStep + 1) {
        inputs.push(schedule[nextEdit]);
        nextEdit++;
      }
      for (const edit of inputs) {
        const submitted = submit(world, edit);
        if (recording) commands.push(submitted);
        edits.push(edit.kind);
      }
      const startedAt = clockMs();
      const result = world.step();
      const endedAt = clockMs();
      const report = JSON.parse(result) as StepReport & { replay?: EngineReplay };
      lastStep = report.step;
      if (playback && lastStep < replay!.endStep) {
        world.take_changes().free();
        playback.port2.postMessage(null);
        return;
      }
      if (recording && (lastStep === stateHashStep || captureReplay)) {
        captureReplay = false;
        report.stateHash = world.state_hash();
        if (replay && replay.stateHash !== report.stateHash) {
          throw new Error(`Replay differs at step ${lastStep}: expected ${replay.stateHash}, got ${report.stateHash}`);
        }
        report.replay = { format: "hestia-replay/1", seed, terrain, terrainId, haufenCount,
          sceneVersion: world.scene_version(), materialVersion: world.material_version(),
          workLimits: JSON.parse(world.work_limits()), wasmSha256, simd, threads, commands,
          endStep: lastStep, stateHash: report.stateHash };
      }
      const timeScale: TimeScaleSample[] = [];
      if (measure) {
        while (endedAt >= secondStart + 1000) {
          timeScale.push({ startAt: secondStart, steps: stepsInSecond, factor: stepsInSecond / 60 });
          secondStart += 1000;
          stepsInSecond = 0;
        }
        stepsInSecond++;
      }
      const projectionStart = measure ? clockMs() : 0;
      const states = readPoses(world);
      const changes = takeChanges(world, terrain, sourceIds);
      if (measure) report.displayProjectionMs = clockMs() - projectionStart;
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
      publish({ type: "step", report, startedAt, endedAt, states, changes, edits, timeScale,
        coreMemoryBytes: measureMemory ? memory.buffer.byteLength : undefined });
      if (playback) {
        playback.port1.close();
        playback.port2.close();
        return;
      }

      if (advanceStep) return;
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
  if (measure && manualSteps) advanceStep = tick;
  else setTimeout(tick, Math.ceil(stepIntervalMs));
}

worker.onmessage = ({ data }) => {
  if (data.type === "probe-core") void probeCore(data).then(result => worker.postMessage(result));
  else if (data.type === "edit") pendingEdits.push(data);
  else if (data.type === "capture-replay") captureReplay = true;
  else if (data.type === "observe-rest") observeRestPoses = true;
  else if (data.type === "advance-step") advanceStep?.();
  else void start(data).catch(reportError);
};
