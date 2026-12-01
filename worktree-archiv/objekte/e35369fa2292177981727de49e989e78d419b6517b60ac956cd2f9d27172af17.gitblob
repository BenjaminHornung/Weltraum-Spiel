import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { registerHooks } from "node:module";
import { cpus, freemem, platform, release, totalmem } from "node:os";
import { fileURLToPath, pathToFileURL } from "node:url";
import { setTimeout } from "node:timers/promises";

const root = new URL("../../", import.meta.url);
const app = new URL("apps/weltraum-browser/", root);
const vendorPath = "vendor/rapier-phy01-positive-margin-r05/";
const vendor = new URL(vendorPath, app);
const built = process.env.HESTIA_R05_BUILD
  ? pathToFileURL(process.env.HESTIA_R05_BUILD.replace(/[\\/]$/, "") + "/")
  : new URL("dist/src/", vendor);
const adapter = new URL("src/hestia-prototype/physics/rapierPort.ts", app);
const sha256 = bytes => createHash("sha256").update(bytes).digest("hex");

// Match the app's extensionless bundler imports. Use the existing compiled vendor package.
registerHooks({
  resolve(specifier, context, next) {
    if (!specifier.startsWith(".")) return next(specifier, context);
    let url = new URL(specifier, context.parentURL);
    const dist = new URL("dist/src/", vendor).href;
    if (url.href.startsWith(dist)) url = new URL(url.href.slice(dist.length), built);
    const path = fileURLToPath(url);
    for (const candidate of [path + ".ts", path + ".js", path + "/index.ts", path + "/index.js", path]) {
      if (!existsSync(candidate)) continue;
      const importAttributes = candidate.endsWith(".json") ? { type: "json" } : context.importAttributes;
      return { ...next(pathToFileURL(candidate).href, { ...context, importAttributes }), importAttributes };
    }
    return next(specifier, context);
  },
});

const { R, initializeHvpRapier } = await import(adapter.href);
const { initSync } = await import(new URL("rapier_wasm3d.js", built));
const { wasmBase64 } = await import(new URL("wasmBytes.js", built));
const { collisionSectors } = await import(new URL("src/hestia-prototype/physics/terrainColliders.ts", app));
const { preparePart } = await import(new URL("src/voxel/structural/componentIndex/partFacts.ts", app));
const { resolveHvpGravity } = await import(new URL("src/hestia-prototype/physics/profile.ts", app));
const { HVP_PHYSICS_DT } = await import(new URL("src/hestia-prototype/physics/tick.ts", app));
const wasmSha256 = sha256(Buffer.from(wasmBase64, "base64"));
assert.equal(wasmSha256, sha256(readFileSync(new URL("src/rapier_wasm3d_bg.wasm", vendor))));
assert.equal(wasmSha256, R.PHY01_SOLVER_PROFILE.wasmSha256);
await initializeHvpRapier();
const wasm = initSync();
const gravity = resolveHvpGravity();
const q = 0.125;
const voxelSize = { x: q, y: q, z: q };
const material = 1;
const density = 2400;
const width = 16;
const zero = { x: 0, y: 0, z: 0 };
const vectors = [[1, 0], [0, 1], [-1, 0], [0, -1]];
const variants = ["mesh-cuboids", "voxels"];
const staticCounts = [8, 1024, 4063];
const steps = 360;
const rounds = Number(process.env.HESTIA_V1_ROUNDS ?? 3);
const editRounds = process.env.HESTIA_V1_ROUNDS ? rounds : 7;
assert(Number.isInteger(rounds) && rounds > 0);
const fixtureUrls = ["S", "M", "L"].map(id => new URL("docs/hestia/engine-v2/lastklassen/" + id + ".json", root));
const fixtures = fixtureUrls.map(url => JSON.parse(readFileSync(url, "utf8")));
const phaseCases = fixtures.map(fixture => ({ id: fixture.id, statics: fixture.staticBlocks, fixture }));
const loadCases = staticCounts.flatMap(statics => [50, 200, 1000].flatMap(bodies =>
  ["resting", "falling"].map(mode => ({ id: mode + "-" + bodies + "-" + statics, statics, bodies, mode }))));
const editCases = staticCounts.flatMap(statics => [1, 64, 5000].map(edits =>
  ({ id: "edit-" + edits + "-" + statics, statics, edits })));

function* volume(min, size) {
  for (let y = min[1]; y < min[1] + size[1]; y++) {
    for (let z = min[2]; z < min[2] + size[2]; z++) {
      for (let x = min[0]; x < min[0] + size[0]; x++) yield [x, y, z];
    }
  }
}

const indexOf = (x, y, z) => x + y * 16 + z * 256;
const key = (x, z) => x + "," + z;
const time = action => {
  const start = performance.now();
  action();
  return performance.now() - start;
};

function terrain(world, scene, variant) {
  const blocks = new Map();
  function getBlock(x, z) { return blocks.get(key(Math.floor(x / width), Math.floor(z / width))); }
  function read(x, y, z) {
    return y >= 0 && y < width ? getBlock(x, z)?.cells[indexOf(x & 15, y, z & 15)] ?? 0 : 0;
  }
  function adjacent(block, dx, dz) {
    return blocks.get(key(block.x / width + dx, block.z / width + dz));
  }
  function expectCell(point, value) { assert.equal(read(...point), value, point.join(",")); }
  function fill(point, value) {
    const [x, y, z] = point;
    assert(y >= 0 && y < width);
    const block = getBlock(x, z);
    block.cells[indexOf(x & 15, y, z & 15)] = value;
    block.custom = true;
    return block;
  }
  const rows = scene.id === "L" || scene.id === "M" ? 32 : 4;
  const layers = scene.fixture?.floorLayers ?? 1;
  const floorCells = new Uint8Array(4096);
  for (const [x, y, z] of volume([0, 0, 0], [16, layers, 16])) floorCells[indexOf(x, y, z)] = 1;
  for (let i = 0; i < scene.statics; i++) {
    const remote = !scene.fixture && i >= 8;
    const column = remote ? 128 + (i - 8) % 64 : i % rows;
    const row = remote ? Math.floor((i - 8) / 64) : Math.floor(i / rows);
    blocks.set(key(column, row), { x: column * width, z: row * width, cells: floorCells });
  }
  function change(point, value) {
    const [x, , z] = point;
    const block = getBlock(x, z);
    if (block.cells === floorCells) block.cells = floorCells.slice();
    return fill(point, value);
  }
  const fixture = scene.fixture;
  const removed = [];
  if (fixture?.supportPerBody) {
    const { minOffset, size } = fixture.supportPerBody;
    for (const origin of positions(fixture.fragments)) {
      for (const point of volume([origin[0] + minOffset[0], minOffset[1], origin[2] + minOffset[2]], size)) {
        expectCell(point, 0);
        change(point, 1);
        removed.push(point);
      }
    }
  }
  if (fixture?.cutVolume) {
    for (const point of volume(fixture.cutVolume.min, fixture.cutVolume.size)) {
      expectCell(point, 0);
      change(point, 1);
      removed.push(point);
    }
  }
  if (fixture) assert.equal(removed.length, fixture.removedCells);
  if (scene.edits) {
    // Identical four-block, 8,192-cell target at every world size, with the same immediate neighbours.
    const target = [...volume([16, 1, 0], [32, 8, 32])];
    for (const point of target) change(point, 1);
    removed.push(...target.slice(-scene.edits));
  }

  const meshCache = new Map();
  function mesh(block) {
    const neighbours = vectors.map(([dx, dz]) => adjacent(block, dx, dz));
    const cacheable = !block.custom && neighbours.every(other => !other?.custom);
    const pattern = neighbours.map(other => other ? "1" : "0").join("");
    if (cacheable && meshCache.has(pattern)) return meshCache.get(pattern);
    const mesh = collisionSectors({
      sizeX: 16, sizeY: 16, sizeZ: 16, cellMeters: q, originMeters: zero,
      readSlot: (x, y, z) => block.cells[indexOf(x, y, z)],
      readHaloSlot: (x, y, z) => read(block.x + x, y, block.z + z),
    }).next().value;
    if (cacheable) meshCache.set(pattern, mesh);
    return mesh;
  }
  function occupied(cells) {
    const coords = [];
    for (const [x, y, z] of volume([0, 0, 0], [16, 16, 16])) {
      if (cells[indexOf(x, y, z)]) coords.push(x, y, z);
    }
    return new Int32Array(coords);
  }
  const floorVoxels = occupied(floorCells);
  function install(block) {
    let descriptor;
    if (variant === "voxels") {
      descriptor = R.ColliderDesc.voxels(block.custom ? occupied(block.cells) : floorVoxels, voxelSize);
    } else {
      const geom = mesh(block);
      descriptor = R.ColliderDesc.trimesh(geom.vertices, geom.indices);
    }
    block.collider = world.createCollider(descriptor.setTranslation(block.x * q, 0, block.z * q).setFriction(0.8));
  }
  for (const block of blocks.values()) install(block);
  if (variant === "voxels") {
    for (const block of blocks.values()) {
      for (const [dx, dz] of vectors.slice(0, 2)) {
        const other = adjacent(block, dx, dz);
        if (other) block.collider.combineVoxelStates(other.collider, dx * width, 0, dz * width);
      }
    }
  }
  const damage = fixture?.impactDamage;
  const damageCells = damage ? [...volume(damage.min, damage.size)] : [];
  function apply(points) {
    const affected = new Set();
    for (const point of points) {
      expectCell(point, 1);
      const [x, y, z] = point;
      const block = change(point, 0);
      const lx = x & 15, lz = z & 15;
      affected.add(block);
      if (variant === "voxels") block.collider.setVoxel(lx, y, lz, false);
      const seam = [lx === 15, lz === 15, lx === 0, lz === 0];
      for (let i = 0; i < seam.length; i++) {
        if (!seam[i]) continue;
        const [dx, dz] = vectors[i];
        const other = adjacent(block, dx, dz);
        if (!other) continue;
        affected.add(other);
        if (variant === "voxels") {
          block.collider.propagateVoxelChange(other.collider, lx, y, lz, dx * width, 0, dz * width);
        }
      }
    }
    if (variant === "mesh-cuboids") {
      for (const block of affected) {
        world.removeCollider(block.collider, true);
        install(block);
      }
    }
    return affected.size;
  }
  return { removed, damageCells, apply, getBlock };
}

function positions(group) {
  const [x, y, z] = group.firstOrigin ?? [0, 0, 0];
  return Array.from({ length: group.count }, (_, i) =>
    [x + (i % group.columns) * group.strideCells, y, z + Math.floor(i / group.columns) * group.strideCells]);
}

function recipe(group) {
  const [sx, sy, sz] = group.size;
  const coords = [], packedRuns = [];
  for (let z = 0; z < sz; z++) {
    for (let y = 0; y < sy; y++) {
      const x0 = group.emptyCornerColumn && z === 0 ? 1 : 0;
      packedRuns.push((material << 16) | ((sx - x0 - 1) << 12) | (z << 8) | (y << 4) | x0);
      for (let x = x0; x < sx; x++) coords.push(x, y, z);
    }
  }
  const oracle = preparePart([0, 0, 0], 0, 1, packedRuns);
  assert.equal(oracle.count, group.cellsPerFragment);
  assert.equal(coords.length / 3, oracle.count);
  return { ...oracle, voxels: new Int32Array(coords) };
}

function makeBodies(world, scene, variant) {
  const bodies = [];
  function add(groupRecipe, point, stackLevel = null) {
    const [x, y, z] = point.map(v => v * q);
    const body = world.createRigidBody(R.RigidBodyDesc.dynamic().setTranslation(x, y, z));
    const addCollider = desc => world.createCollider(desc.setDensity(density).setFriction(0.8), body);
    const colliders = [];
    if (variant === "voxels") {
      colliders.push(addCollider(R.ColliderDesc.voxels(groupRecipe.voxels, voxelSize)));
    } else {
      for (const { min, max } of groupRecipe.shapes) {
        const half = max.map((value, i) => (value - min[i]) * q / 2);
        const center = max.map((value, i) => (value + min[i]) * q / 2);
        colliders.push(addCollider(R.ColliderDesc.cuboid(...half).setTranslation(...center)));
      }
    }
    body.recomputeMassPropertiesFromColliders();
    const actualCom = body.localCom();
    const { centerOfMassMeters, totalMassKg } = groupRecipe.mass;
    const massErrorKg = Math.abs(body.mass() - totalMassKg);
    const comErrorM = Math.hypot(actualCom.x - centerOfMassMeters.x, actualCom.y - centerOfMassMeters.y,
      actualCom.z - centerOfMassMeters.z);
    bodies.push({ body, colliders, x, z, stackLevel, minY: y, massErrorKg, comErrorM, totalMassKg });
  }
  if (scene.fixture) {
    for (const group of [scene.fixture.fragments, scene.fixture.smallParts]) {
      if (!group.count) continue;
      const shape = recipe(group);
      for (const point of positions(group)) add(shape, point);
    }
  } else if (scene.bodies) {
    const unit = recipe({ size: [1, 1, 1], cellsPerFragment: 1 });
    const stacked = scene.mode === "resting" ? Math.floor(scene.bodies / 8) : 0;
    const baseCount = scene.bodies - stacked;
    for (let i = 0; i < scene.bodies; i++) {
      const level = i < baseCount ? 0 : 1;
      const slot = level ? i - baseCount : i;
      add(unit, [1 + (slot % 56) * 1.12, (scene.mode === "falling" ? 8 : 1) + level * 1.02,
        1 + Math.floor(slot / 56) * 1.12], level);
    }
  }
  return bodies;
}

function contactCounts(world, bodies) {
  const pairs = new Set();
  let points = 0, solverPoints = 0;
  for (const { colliders } of bodies) for (const collider of colliders) {
    world.contactPairsWith(collider, other => {
      const key = [collider.handle, other.handle].sort((a, b) => a - b).join("/");
      if (pairs.has(key)) return;
      pairs.add(key);
      world.contactPair(collider, other, manifold => {
        points += manifold.numContacts();
        solverPoints += manifold.numSolverContacts();
      });
    });
  }
  return { broadPairs: pairs.size, points, solverPoints };
}

function checkBodies(bodies) {
  const result = { settlingFailures: 0, stackFailures: 0, throughFloor: 0, nonFinite: 0,
    asleep: 0, massFailures: 0, comFailures: 0, maxMassErrorKg: 0, maxComErrorM: 0,
    minBodyYM: null, maxFinalLinearSpeedMps: 0, maxFinalAngularSpeedRadps: 0 };
  for (const entry of bodies) {
    const { body } = entry;
    const p = body.translation();
    const v = body.linvel(), w = body.angvel();
    const speed = Math.hypot(v.x, v.y, v.z), spin = Math.hypot(w.x, w.y, w.z);
    if (![p.x, p.y, p.z, speed, spin, entry.massErrorKg, entry.comErrorM].every(Number.isFinite)) {
      result.nonFinite++;
      continue;
    }
    if (body.isSleeping()) result.asleep++;
    if (speed > 0.05 || spin > 0.1) result.settlingFailures++;
    if (entry.minY < -q) result.throughFloor++;
    if (entry.stackLevel === 1 && (p.y < 1.5 * q || Math.hypot(p.x - entry.x, p.z - entry.z) > q / 2)) {
      result.stackFailures++;
    }
    if (entry.massErrorKg > Math.max(1e-5, entry.totalMassKg * 1e-5)) result.massFailures++;
    if (entry.comErrorM > 1e-5) result.comFailures++;
    result.maxMassErrorKg = Math.max(result.maxMassErrorKg, entry.massErrorKg);
    result.maxComErrorM = Math.max(result.maxComErrorM, entry.comErrorM);
    result.minBodyYM = Math.min(result.minBodyYM ?? Infinity, entry.minY);
    result.maxFinalLinearSpeedMps = Math.max(result.maxFinalLinearSpeedMps, speed);
    result.maxFinalAngularSpeedRadps = Math.max(result.maxFinalAngularSpeedRadps, spin);
  }
  return result;
}

function memory() {
  const { rss, heapUsed, external, arrayBuffers } = process.memoryUsage();
  return { rss, heapUsed, external, arrayBuffers, wasmLinear: wasm.memory.buffer.byteLength };
}

function editWitness(ground, point) {
  const [x, y, z] = point;
  const ray = new R.Ray({ x: (x + 0.5) * q, y: (y + 1.75) * q, z: (z + 0.5) * q }, { x: 0, y: -1, z: 0 });
  const distance = ground.getBlock(x, z).collider.castRay(ray, q, true);
  return Number.isFinite(distance) && distance >= 0;
}

function publishedWitness(world, point) {
  const [x, y, z] = point;
  const ray = new R.Ray({ x: (x + 0.5) * q, y: (y + 1.75) * q, z: (z + 0.5) * q }, { x: 0, y: -1, z: 0 });
  return world.castRay(ray, q, true) !== null;
}

function run(scene, variant) {
  global.gc?.();
  const baselineMemory = memory();
  const world = new R.World({ x: 0, y: -gravity, z: 0 });
  world.timestep = HVP_PHYSICS_DT;
  try {
    const ground = terrain(world, scene, variant);
    const bodies = makeBodies(world, scene, variant);
    assert.equal(world.bodies.len(), scene.bodies ?? ((scene.fixture?.fragments.count ?? 0) + (scene.fixture?.smallParts.count ?? 0)));
    const counts = { bodies: bodies.length, statics: scene.statics, colliders: world.colliders.len() };
    const supported = scene.fixture?.supportPerBody ? bodies[0] : null;
    const initialSupportY = supported?.body.translation().y;
    if (supported) {
      for (let i = 0; i < 6; i++) world.step();
    } else if (scene.mode === "resting") {
      for (let i = 0; i < 240; i++) world.step();
    }
    const supportYBeforeEdit = supported?.body.translation().y;
    const unchangedStepMs = [];
    if (scene.edits) {
      world.step();
      for (let i = 0; i < 12; i++) unchangedStepMs.push(time(() => world.step()));
    }
    const readyMemory = memory();
    const witness = ground.removed.at(-1);
    const edits = [];
    if (witness) {
      const before = editWitness(ground, witness);
      let affectedBlocks;
      const ms = time(() => { affectedBlocks = ground.apply(ground.removed); });
      edits.push({ kind: "initial", step: 0, cells: ground.removed.length, affectedBlocks, ms,
        geometryBefore: before, geometryAfter: editWitness(ground, witness) });
    }
    const stepMs = [];
    const contacts = [];
    const impact = scene.fixture?.impactDamage;
    for (let i = 0; i < (scene.edits ? 4 : steps); i++) {
      const impactBody = impact && edits.length === 1 ? bodies[impact.witnessFragment] : null;
      const beforeVy = impactBody?.body.linvel().y;
      stepMs.push(time(() => world.step()));
      if (scene.edits && i === 0) edits[0].publishedAfterStep = publishedWitness(world, witness);
      for (const entry of bodies) entry.minY = Math.min(entry.minY, entry.body.translation().y);
      if ([0, 15, 30, 60, 120, steps - 1].includes(i)) contacts.push({ step: i, ...contactCounts(world, bodies) });
      if (impactBody && beforeVy < -0.05) {
        const point = ground.damageCells[0];
        const floor = ground.getBlock(point[0], point[2]).collider;
        let points = 0;
        for (const collider of impactBody.colliders) world.contactPair(collider, floor, manifold => {
          points += manifold.numContacts();
        });
        const afterVy = impactBody.body.linvel().y;
        const impulse = impactBody.body.mass() * (afterVy - beforeVy + gravity * HVP_PHYSICS_DT);
        if (points > 0 && impulse > 0.01) {
          const before = editWitness(ground, point);
          let affectedBlocks;
          const ms = time(() => { affectedBlocks = ground.apply(ground.damageCells); });
          edits.push({ kind: "impact", step: i + 1, cells: ground.damageCells.length, affectedBlocks, ms,
            netVerticalImpulseEstimateNs: impulse, contactPoints: points, beforeVy, afterVy,
            geometryBefore: before, geometryAfter: editWitness(ground, point) });
        }
      }
    }
    const supportedDrop = supported ? { initialY: initialSupportY, beforeEditY: supportYBeforeEdit,
      minAfterEditY: supported.minY } : null;
    return { counts, memory: { baseline: baselineMemory, ready: readyMemory, final: memory() }, unchangedStepMs, stepMs, edits, contacts,
      supportedDrop, impactTriggered: impact ? edits.length === 2 : null, stability: checkBodies(bodies) };
  } finally { world.free(); }
}

function cpuSnapshot() {
  const sums = { idle: 0, total: 0 };
  for (const { times } of cpus()) {
    sums.idle += times.idle;
    sums.total += Object.values(times).reduce((a, b) => a + b, 0);
  }
  return { ...sums, processCpu: process.cpuUsage(), at: new Date().toISOString(), freeBytes: freemem() };
}

function cpuInterval(before, after) {
  const total = after.total - before.total;
  const active = total - (after.idle - before.idle);
  const processMs = (after.processCpu.user - before.processCpu.user + after.processCpu.system - before.processCpu.system) / 1000;
  return { before, after, systemBusyPercent: total ? active / total * 100 : null,
    otherBusyPercent: total ? Math.max(0, active - processMs) / total * 100 : null };
}

async function background() {
  const before = cpuSnapshot();
  await setTimeout(2000);
  return cpuInterval(before, cpuSnapshot());
}

const output = process.argv[2];
assert(output, "Provide a new output JSON path inside the spike");
const target = new URL(output, import.meta.url);
assert(target.href.startsWith(new URL("./", import.meta.url).href) && !existsSync(target), "Use a new output inside the spike");
const pattern = new RegExp(process.argv[3] ?? ".*");
const cases = [...phaseCases, ...loadCases, ...editCases].filter(scene => pattern.test(scene.id));
assert(cases.length, "No matching scenes");
const results = {
  planCommit: "660fa69fab70dfa9cdde0d306da73e520a20e63e",
  node: process.version, platform: platform(), osRelease: release(), cpu: cpus()[0]?.model,
  logicalCpus: cpus().length, totalRamBytes: totalmem(), browser: null, gpu: null, refreshHz: null,
  dt: HVP_PHYSICS_DT, gravity, steps, rounds, editRounds, wasmSha256, solver: R.PHY01_SOLVER_VERSION,
  solverPackage: R.PHY01_SOLVER_PROFILE.packageRevision,
  hashes: Object.fromEntries([
    ...fixtureUrls,
    new URL(import.meta.url),
    adapter,
    new URL("src/hestia-prototype/physics/rapier021Candidate.ts", app),
    new URL("rapier_wasm3d.js", built),
  ].map(url => [url.pathname.split("/").at(-1), sha256(readFileSync(url))])),
  background: { before: await background(), after: null },
  samples: [],
};
function save() { writeFileSync(target, JSON.stringify(results) + "\n"); }

for (let round = -1; round < Math.max(rounds, editRounds); round++) {
  for (const scene of (round % 2 === 0 ? cases : [...cases].reverse())) {
    if (round >= (scene.edits ? editRounds : rounds)) continue;
    for (const variant of (round % 2 === 0 ? variants : [...variants].reverse())) {
      const before = cpuSnapshot();
      let record;
      try {
        record = run(scene, variant);
      } catch (error) {
        record = { error: error.stack ?? String(error) };
      }
      const host = cpuInterval(before, cpuSnapshot());
      results.samples.push({ round, warmup: round < 0, scene: scene.id, variant, host, ...record });
      console.log(round, scene.id, variant, record.error ? "FAIL " + record.error.split("\n")[0] : "ok");
      save();
    }
  }
}
results.background.after = await background();
save();
if (results.samples.some(sample => sample.error)) process.exitCode = 1;
