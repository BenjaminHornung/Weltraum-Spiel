import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";

const variant = process.argv[2] ?? "scalar";
const horizon = Number(process.argv[3] ?? 14400);
const folder = process.argv[4] ?? resolve("apps/weltraum-browser/public/engine-v2", variant);
const bytes = await readFile(resolve(folder, "hestia_core_bg.wasm"));
const { default: init, World } = await import(pathToFileURL(resolve(folder, "hestia_core.js")));
await init({ module_or_path: bytes });
const world = new World(17845293n, 4, 200);
const queueKeys = ["editsWaiting", "editsInProgress", "generationPending", "connectivityPending",
  "releaseQueueLength", "impactPending", "flightPackets", "looseActiveCells"];
const samples = [];
const byteTransitions = [];
let previousBytes;
const lastNonzero = {};
const movement = { lastOver1: 0, lastOver10: 0, maxLast60BeforeTestEnd: 0 };
const max = { maxTerrainPenetrationM: 0, bodies: 0, packets: 0, looseActive: 0 };
let detached = 0, newBodies = 0, firstQuiet, firstSettled, firstStable600, atTestEnd, report;
function compact(row) {
  const keys = ["step", "initialCells", "terrainCells", "looseCells", "bodyCells", "particleCells",
    "directRemovedCellsTotal", "implicitLostCellsTotal", ...queueKeys, "oldestPacketWaitSteps",
    "activeBodies", "bodyCount", "newBodies", "movingBodies", "returnedBodies", "changedTerrainBlocks",
    "maxPoseDeltaMmPerSecond", "maxQuietPoseDeltaMmPerSecond", "looseWorkUnits", "workUnits",
    "restQuietWindowEndStep", "restSettledStep", "restStableSteps"];
  return Object.fromEntries(keys.map(key => [key, row[key]]));
}
function takeBodies() {
  const snapshot = world.bodies();
  try {
    const ids = snapshot.ids(), sleeping = snapshot.sleeping(), poses = snapshot.poses();
    return Array.from(ids, (id, index) => ({
      id, sleeping: sleeping[index] === 1,
      position: [...poses.subarray(index * 7, index * 7 + 3)],
    }));
  } finally { snapshot.free(); }
}
function takePackets() {
  const snapshot = world.take_display_changes(false);
  try {
    const counts = snapshot.particle_cell_counts(), materials = snapshot.particle_material_ids();
    const positions = snapshot.particle_positions();
    const directions = [[0, 0, 0], [-1, 0, 0], [1, 0, 0], [0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1]];
    return Array.from(counts, (cells, index) => {
      const position = [...positions.subarray(index * 3, index * 3 + 3)];
      const origin = position.map(axis => Math.floor(axis * 8));
      const neighborhood = directions.map(offset => {
        const cell = origin.map((axis, i) => axis + offset[i]);
        return { cell, material: world.terrain_material_at(...cell) };
      });
      return { cells, material: materials[index], position, neighborhood };
    });
  } finally { snapshot.free(); }
}
try {
  if (typeof world.house_diag_slots_now === "function") {
    previousBytes = world.house_diag_slots_now();
    byteTransitions.push({ step: 0, bytes: JSON.parse(previousBytes) });
  }
  world.submit_house_side_blast();
  for (let step = 1; step <= horizon; step++) {
    report = JSON.parse(world.step());
    if (previousBytes !== undefined) {
      const currentBytes = world.house_diag_slots_now();
      if (currentBytes !== previousBytes) {
        byteTransitions.push({ step, bytes: JSON.parse(currentBytes) });
        previousBytes = currentBytes;
      }
    }
    if (report.initialCells !== report.terrainCells + report.looseCells + report.bodyCells
      + report.particleCells + report.directRemovedCellsTotal + report.implicitLostCellsTotal + report.unspawnedCells) {
      throw new Error(`cell balance at step ${step}`);
    }
    newBodies += report.newBodies;
    detached += report.stabilityReleasedCells;
    max.maxTerrainPenetrationM = Math.max(max.maxTerrainPenetrationM, report.maxTerrainPenetrationM);
    max.bodies = Math.max(max.bodies, report.bodyCount);
    max.packets = Math.max(max.packets, report.flightPackets);
    max.looseActive = Math.max(max.looseActive, report.looseActiveCells);
    for (const key of [...queueKeys, "activeBodies", "returnedBodies", "newBodies", "changedTerrainBlocks"]) {
      if (report[key] > 0) lastNonzero[key] = step;
    }
    if (report.maxPoseDeltaMmPerSecond > 1) movement.lastOver1 = step;
    if (report.maxPoseDeltaMmPerSecond > 10) movement.lastOver10 = step;
    if (3540 < step && step <= 3600) {
      movement.maxLast60BeforeTestEnd = Math.max(movement.maxLast60BeforeTestEnd, report.maxPoseDeltaMmPerSecond);
    }
    if (report.restQuietWindowEndStep != null) firstQuiet ??= report.restQuietWindowEndStep;
    if (report.restSettledStep != null) firstSettled ??= report.restSettledStep;
    if (report.restStableSteps >= 600) firstStable600 ??= step;
    if (step <= 10 || step % 120 === 0 || (3590 <= step && step <= 3610)) samples.push(compact(report));
    if (step === 3600) {
      atTestEnd = { report: compact(report), bodies: takeBodies(), packets: takePackets(),
        retirement: JSON.parse(world.retirement_diagnostics()) };
    }
    world.take_changes().free();
    if (atTestEnd && firstStable600) break;
  }
  console.log(JSON.stringify({ variant, horizon, wasmSha256: createHash("sha256").update(bytes).digest("hex"),
    atTestEnd, final: compact(report), finalBodies: takeBodies(), finalPackets: takePackets(),
    max, newBodies, detached, movement, lastNonzero,
    firstQuiet, firstSettled, firstStable600, samples,
    ...(previousBytes === undefined ? {} : { byteTransitions }),
    ...(typeof world.take_house_diag === "function" ? { commitEvents: JSON.parse(world.take_house_diag()) } : {}) }, null, 2));
} finally {
  world.free();
}
