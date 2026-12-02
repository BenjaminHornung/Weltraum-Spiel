import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { gunzipSync } from "node:zlib";

const [out, preview] = process.argv.slice(2);
const fixedFixture = out === "--fixed-fixture";
const spherePlan = out === "--plan-spheres";
if (!out || !preview) throw new Error(
  "Usage: node harte-grenzen-halle.mjs <evidence directory> <frozen preview dist> [case directories]\n" +
  "       node harte-grenzen-halle.mjs --fixed-fixture <fixture JSON> [public or dist] [end step]\n" +
  "       node harte-grenzen-halle.mjs --plan-spheres <archived serial report> <frozen preview dist>",
);
const assets = fixedFixture || spherePlan ? process.argv[4] ?? "apps/weltraum-browser/public" : preview;
const prefix = join(resolve(assets), "engine-v2", "simd");
const bytes = await readFile(join(prefix, "hestia_core_bg.wasm"));
const sha = createHash("sha256").update(bytes).digest("hex");
const { default: init, World } = await import(pathToFileURL(join(prefix, "hestia_core.js")).href);
await init({ module_or_path: bytes });

if (spherePlan) {
  const { endReplay: recipe } = JSON.parse(await readFile(preview, "utf8"));
  assert.equal(recipe.terrain, "halle");
  assert.equal(recipe.threads, 0);
  assert.equal(recipe.simd, true);
  assert.equal(recipe.endStep, 1800);
  assert.equal(recipe.commands.length, 120);
  const masonry = World.material_id("hallMasonry");
  const { workBudgetMs, particleThreshold, activeLimit } = recipe.workLimits;
  function run(inspect) {
    const world = new World(BigInt(recipe.seed), recipe.terrainId, recipe.haufenCount);
    world.configure_work(workBudgetMs, particleThreshold, activeLimit);
    const blocks = new Map();
    function inspectChanges(report) {
      const changes = world.take_changes();
      try {
        const keys = changes.block_keys(), bits = changes.block_bits();
        for (let index = 0; index < keys.length / 3; index++) {
          const key = Array.from(keys.subarray(index * 3, index * 3 + 3));
          const block = bits.subarray(index * 512, (index + 1) * 512);
          if (block.some(Boolean)) blocks.set(key.join(","), { key, block });
          else blocks.delete(key.join(","));
        }
        const material = changes.particle_material_ids();
        const packetCells = changes.particle_cell_counts();
        const newMasonryParticles = packetCells.reduce((sum, cells, index) => sum + (material[index] === masonry ? cells : 0), 0);
        inspect(world, report, blocks, newMasonryParticles);
      } finally {
        changes.free();
      }
    }
    try {
      inspectChanges(null);
      let next = 0;
      for (let step = 1; step <= recipe.endStep; step++) {
        while (recipe.commands[next]?.step === step) {
          const edit = recipe.commands[next++];
          assert.equal(edit.kind, "sphere");
          world.submit_sphere(...edit.cell, edit.radius, edit.impulse);
        }
        const report = JSON.parse(world.step());
        assert.equal(report.step, step);
        inspectChanges(report);
      }
      assert.equal(next, recipe.commands.length);
      return world.state_hash();
    } finally {
      world.free();
    }
  }
  const rows = [];
  let firstReturn, lastReturn, firstMovement, rolling = 0, peak = 0, peakWindow, peakStep, peakTerrainChange;
  const stateHash = run((_world, row, _blocks, particleCells) => {
    if (!row) return;
    const terrainChange = row.terrainCells - (rows.at(-1)?.terrainCells ?? row.initialCells);
    if (!peakTerrainChange || terrainChange < peakTerrainChange.cells) {
      peakTerrainChange = { step: row.step, cells: terrainChange };
    }
    rows.push({ step: row.step, overload: row.overloadParticleCells, masonryParticles: particleCells, terrainCells: row.terrainCells });
    const transfers = row.returnTransfers.filter(transfer => transfer.terrainCells > 0);
    if (transfers.length) {
      firstReturn ??= { step: row.step, transfers };
      lastReturn = { step: row.step, transfers };
    }
    if (row.movingBodies) firstMovement ??= row.step;
    if (!peakStep || row.overloadParticleCells > peakStep.cells) peakStep = { step: row.step, cells: row.overloadParticleCells };
    rolling += row.overloadParticleCells;
    if (rows.length > 8) rolling -= rows.at(-9).overload;
    if (rolling > peak) {
      peak = rolling;
      peakWindow = { start: Math.max(1, row.step - 7), end: row.step, cells: rolling };
    }
  });
  const marks = [...new Set([firstMovement, 900,
    ...(peakWindow ? [peakWindow.start - 60, peakWindow.start - 12, peakWindow.start - 3, peakWindow.start, peakWindow.end,
      peakWindow.end + 1, peakWindow.end + 40]
      : [peakTerrainChange.step - 3, peakTerrainChange.step, peakTerrainChange.step + 3, peakTerrainChange.step + 40]),
    ...(peakStep?.cells ? [peakStep.step - 2, peakStep.step, peakStep.step + 3] : []),
    ...[firstReturn, lastReturn].filter(Boolean).flatMap(({ step }) => [step - 2, step, step + 3]),
  ].filter(step => step > 0 && step < recipe.endStep - 3))].sort((a, b) => a - b);
  let masonryParticles = 0, masonryLoss = 0;
  const masonryStock = [];
  const checkpoints = new Set([0, ...marks, recipe.endStep]);
  const repeatedHash = run((world, row, blocks, newMasonryParticles) => {
    masonryParticles += newMasonryParticles;
    masonryLoss += (row?.implicitLosses ?? []).filter(loss => loss.materialId === masonry).reduce((sum, loss) => sum + loss.cellCount, 0);
    const step = row?.step ?? 0;
    if (!checkpoints.has(step)) return;
    let terrainMasonry = 0, roofLevelMasonry = 0;
    for (const { key: [bx, by, bz], block } of blocks.values()) {
      for (let bit = 0; bit < 4096; bit++) {
        if (!(block[bit >> 3] & (1 << (bit & 7)))) continue;
        const x = bx * 16 + (bit & 15), y = by * 16 + ((bit >> 4) & 15), z = bz * 16 + (bit >> 8);
        if (world.terrain_material_at(x, y, z) !== masonry) continue;
        terrainMasonry++;
        if (x >= 24 && x < 136 && y >= 34 && y < 42 && z >= 8 && z < 120) roofLevelMasonry++;
      }
    }
    masonryStock.push({ step, terrainMasonry, roofLevelMasonry, masonryParticles, masonryLoss,
      terrainMassKg: row?.terrainMassKg, bodyMassKg: row?.bodyMassKg, particleMassKg: row?.particleMassKg,
      directRemovedMassKg: row?.directRemovedMassKg, implicitLostMassKg: row?.implicitLostMassKg });
  });
  assert.equal(repeatedHash, stateHash);
  assert.equal(masonryStock[0].roofLevelMasonry, 112 * 8 * 112);
  console.log(JSON.stringify({ wasmSha256: sha, stateHash, marks, firstMovement, firstReturn, lastReturn, peakWindow, peakStep, peakTerrainChange,
    masonryMaterialId: masonry, masonryKgPerCell: 1800 * .125 ** 3, masonryStock, rows }, null, 2));
  process.exit(0);
}

function continueFixture(replay, endStep) {
  assert.equal(sha, replay.wasmSha256);
  assert.equal(replay.terrain, "halle");
  assert.equal(replay.threads, 0);
  assert.equal(replay.simd, true);
  assert.ok(Number.isSafeInteger(endStep) && endStep >= replay.endStep);
  assert.equal(replay.commands.length, 1);
  const [command] = replay.commands;
  assert.equal(command.kind, "structure-blast");
  const world = new World(BigInt(replay.seed), replay.terrainId, replay.haufenCount);
  const checkpoints = new Set([replay.endStep, 240, 600, 900, 1800, endStep]);
  const roofBounds = [[24, 34, 8], [136, 42, 120]];
  const bodies = new Map(), events = [], samples = [];
  const particleCells = {}, lossCells = {};
  const first = {};
  let firstParticleStep, lastReturnStep, returnedCells = 0, returnCount = 0;
  let recordedHash;
  try {
    assert.equal(world.scene_version(), replay.sceneVersion);
    assert.equal(world.material_version(), replay.materialVersion);
    const { workBudgetMs, particleThreshold, activeLimit } = replay.workLimits;
    world.configure_work(workBudgetMs, particleThreshold, activeLimit);
    assert.deepEqual(JSON.parse(world.work_limits()), replay.workLimits);
    world.take_changes().free();
    for (let step = 1; step <= endStep; step++) {
      if (step === command.step) world.submit_structure_blast();
      const report = JSON.parse(world.step());
      assert.equal(report.step, step);
      assert.equal(report.terrainCells + report.bodyCells + report.particleCells + report.unspawnedCells +
        report.directRemovedCellsTotal + report.implicitLostCellsTotal, report.initialCells, `cell balance at ${step}`);
      assert.equal(report.terrainMassKg + report.bodyMassKg + report.particleMassKg + report.unspawnedMassKg +
        report.directRemovedMassKg + report.implicitLostMassKg, report.initialMassKg, `mass balance at ${step}`);
      assert.ok(report.workUnits <= report.workAvailableUnits, `work budget at ${step}`);
      const changes = world.take_changes();
      const removed = Array.from(changes.removed_ids(), id => {
        const body = bodies.get(id);
        bodies.delete(id);
        return { id, cells: body?.cells ?? null, originalRoofCells: body?.originalRoofCells ?? null };
      });
      const origins = changes.body_origins(), offsets = changes.body_offsets(), voxels = changes.body_cells();
      const published = Array.from(changes.body_ids(), (id, index) => {
        const origin = Array.from(origins.subarray(3 * index, 3 * index + 3));
        let originalRoofCells = 0;
        for (let cell = offsets[index]; cell < offsets[index + 1]; cell++) {
          if (origin.every((value, axis) => {
            const coordinate = value + voxels[3 * cell + axis];
            return coordinate >= roofBounds[0][axis] && coordinate < roofBounds[1][axis];
          })) originalRoofCells++;
        }
        const body = { id, origin, cells: offsets[index + 1] - offsets[index], originalRoofCells };
        bodies.set(id, body);
        return body;
      });
      const emitted = {};
      const ids = changes.particle_material_ids(), counts = changes.particle_cell_counts();
      assert.equal(ids.length, counts.length);
      for (let i = 0; i < ids.length; i++) {
        emitted[ids[i]] = (emitted[ids[i]] ?? 0) + counts[i];
        particleCells[ids[i]] = (particleCells[ids[i]] ?? 0) + counts[i];
      }
      changes.free();
      const bodyCells = [...bodies.values()].reduce((sum, body) => sum + body.cells, 0);
      assert.equal(bodyCells + report.pendingImpactCells, report.bodyCells, `body ledger at ${step}`);
      assert.equal(Object.values(particleCells).reduce((a, b) => a + b, 0), report.particleCells);
      const transfers = report.returnTransfers;
      if (transfers.length) {
        first.return ??= step;
        lastReturnStep = step;
        returnCount += transfers.length;
        returnedCells += transfers.reduce((sum, transfer) => sum + transfer.terrainCells, 0);
      }
      for (const loss of report.implicitLosses) {
        lossCells[loss.materialId] = (lossCells[loss.materialId] ?? 0) + loss.cellCount;
      }
      assert.equal(Object.values(lossCells).reduce((a, b) => a + b, 0), report.implicitLostCellsTotal);
      if (report.releasedBodies) first.release ??= step;
      if (report.movingBodies) first.movement ??= step;
      if (bodies.size > report.activeBodies) first.sleepingBody ??= step;
      if (bodies.size && report.activeBodies === 0) first.allBodiesSleeping ??= step;
      if (report.restSettledStep !== null) first.reportedRest ??= report.restSettledStep;
      if (emitted[5]) firstParticleStep ??= step;
      if (removed.length || published.length || ids.length || transfers.length || report.implicitLosses.length) {
        events.push({ step, removed, published, particlesByMaterial: emitted, transfers, implicitLosses: report.implicitLosses });
      }
      if (step === replay.endStep) {
        recordedHash = world.state_hash();
        assert.equal(recordedHash, replay.stateHash, "Wrong recorded state before continuation");
      }
      if (checkpoints.has(step)) {
        samples.push({
          step, stateHash: world.state_hash(), terrainCells: report.terrainCells, bodyCells, pendingImpactCells: report.pendingImpactCells,
          particleCellsByMaterial: { ...particleCells }, implicitLossCellsByMaterial: { ...lossCells },
          activeBodies: report.activeBodies, restSettledStep: report.restSettledStep,
          returnedCells, returnCount, bodies: [...bodies.values()],
          retirementDiagnostics: JSON.parse(world.retirement_diagnostics()),
        });
      }
    }
    return {
      replay, continuedThroughStep: endStep, recordedHash, first, firstRoofParticle: firstParticleStep ?? null,
      lastReturnStep: lastReturnStep ?? null, returnedCells, returnCount,
      particleCellsByMaterial: particleCells, implicitLossCellsByMaterial: lossCells,
      samples, events,
    };
  } finally {
    world.free();
  }
}

if (fixedFixture) {
  const fixture = JSON.parse(await readFile(preview, "utf8"));
  const result = continueFixture(fixture.fixedReplay ?? fixture.endReplay ?? fixture, Number(process.argv[5] ?? 3600));
  await new Promise((resolve, reject) => {
    process.stdout.write(JSON.stringify(result, null, 2) + "\n", error => error ? reject(error) : resolve());
  });
  process.exit(0);
}

const summaries = {};
const cases = process.argv.length > 4 ? process.argv.slice(4) : ["sprengung", "kontrolle"];
for (const name of cases) {
  const folder = join(out, name);
  const run = JSON.parse(await readFile(join(folder, "lauf.json"), "utf8"));
  const { steps, membership, frames } = JSON.parse(gunzipSync(await readFile(join(folder, "schritte.json.gz"))));
  const replay = run.endReplay;
  assert.equal(sha, replay.wasmSha256);
  assert.equal(steps.length, replay.endStep);
  assert.equal(membership.length, replay.endStep);
  const world = new World(BigInt(replay.seed), replay.terrainId, replay.haufenCount);
  const { workBudgetMs, particleThreshold, activeLimit } = replay.workLimits;
  world.configure_work(workBudgetMs, particleThreshold, activeLimit);
  world.take_changes().free();
  const present = new Map();
  const events = [];
  const rolling = [];
  let command = 0;
  let mismatchingCells = 0, mismatchingMembership = 0, accountErrors = 0;
  let pendingPeak = null;
  let transferFirst = null, transferLast = null, returnCount = 0, returnedCells = 0;
  try {
    for (const [index, { report }] of steps.entries()) {
      while (replay.commands[command]?.step === report.step) {
        const edit = replay.commands[command++];
        if (edit.kind === "structure-blast") world.submit_structure_blast();
        else if (edit.kind === "sphere") world.submit_sphere(...edit.cell, edit.radius, edit.impulse);
        else {
          assert.equal(edit.kind, "cut");
          world.submit(0, ...edit.cell);
        }
      }
      world.step();
      world.take_changes().free();
      const { step, removed, bodies, terrainBlocks, stateIds, sleeping, particles = [] } = membership[index];
      assert.equal(step, report.step);
      const removedMembers = removed.map(id => ({ id, cells: present.get(id) ?? null }));
      for (const id of removed) present.delete(id);
      const published = bodies.map(body => ({ id: body.id, cells: body.members.length / 3 }));
      for (const body of published) present.set(body.id, body.cells);
      const visibleBodyCells = [...present.values()].reduce((sum, cells) => sum + cells, 0);
      const pendingImpactCells = report.pendingImpactCells;
      if (visibleBodyCells + pendingImpactCells !== report.bodyCells) mismatchingCells++;
      if (stateIds.length !== present.size || stateIds.some(id => !present.has(id))) mismatchingMembership++;
      if (report.terrainCells + report.bodyCells + report.particleCells + report.unspawnedCells +
        report.directRemovedCellsTotal + report.implicitLostCellsTotal !== report.initialCells) accountErrors++;
      const transfers = report.returnTransfers.filter(transfer => transfer.terrainCells > 0);
      if (transfers.length) {
        transferFirst ??= step;
        transferLast = step;
        returnCount += transfers.length;
        returnedCells += transfers.reduce((sum, row) => sum + row.terrainCells, 0);
      }
      const row = {
        step, terrainCells: report.terrainCells, changedTerrainBlocks: terrainBlocks.length / 3,
        bodyCells: report.bodyCells, visibleBodyCells, visibleBodyIds: [...present.keys()], pendingImpactCells,
        particleCells: report.particleCells, implicitLost: report.implicitLostCellsTotal,
        overloadCells: report.overloadParticleCells,
        directRemoved: report.directRemovedCellsTotal,
        material5ParticlePackets: particles.filter(particle => particle.material === 5).length,
        material5ParticleCells: particles.reduce((sum, particle) => sum + (particle.material === 5 ? particle.cells : 0), 0),
        terrainMassKg: report.terrainMassKg, bodyMassKg: report.bodyMassKg, particleMassKg: report.particleMassKg,
        removed: removedMembers, published, transfers, implicitLosses: report.implicitLosses,
        moving: report.movingBodies, awake: report.activeBodies,
        sleeping: stateIds.filter((_, idx) => sleeping[idx]),
      };
      if (!pendingPeak || pendingImpactCells > pendingPeak.pendingImpactCells) pendingPeak = row;
      if (removed.length || published.length || transfers.length || report.implicitLosses.length ||
        pendingImpactCells !== rolling.at(-1)?.pendingImpactCells) events.push(row);
      rolling.push(row);
    }
    assert.equal(command, replay.commands.length);
    const confirmedEndHash = world.state_hash();
    assert.equal(confirmedEndHash, replay.stateHash, "Retirement diagnostic requires an exact replay-end match");
    const diagnostics = JSON.parse(world.retirement_diagnostics());
    const before = steps[(replay.commands[0]?.step ?? 2) - 2]?.report;
    const last = steps.at(-1).report;
    summaries[name] = {
      route: run.route, wasmSha256: sha, replay, pictures: run.pictures, steps: steps.length, confirmedEndHash,
      firstRelease: steps.find(({ report }) => report.releasedBodies > 0)?.report.step ?? null,
      firstMovement: steps.find(({ report }) => report.movingBodies > 0)?.report.step ?? null,
      firstImpact: steps.find(({ report }) => report.pendingImpactCells > 0 || report.impactBodyFragments > 0)?.report.step ?? null,
      lastMovement: steps.findLast(({ report }) => report.movingBodies > 0)?.report.step ?? null,
      transferFirst, transferLast, returnCount, returnedCells, pendingPeak, final: rolling.at(-1),
      beforeTerrainCells: before?.terrainCells ?? last.initialCells,
      endConnectivityPending: last.connectivityPending, endReleaseQueueLength: last.releaseQueueLength,
      endImpactPending: last.impactPending, endDetachedWaitingCells: last.detachedWaitingCells,
      directRemovedCells: last.directRemovedCellsTotal, fragmentCells: last.fragmentCellsTotal,
      fragmentParticleCells: last.fragmentParticleCellsTotal, mismatchingCells, mismatchingMembership, accountErrors, diagnostics,
      gpuPotentialGap: frames.filter(frame => rolling[frame.step - 1]?.pendingImpactCells > 0)
        .map(frame => ({ frame: frame.frame, step: frame.step, pending: rolling[frame.step - 1].pendingImpactCells,
          bodyIds: rolling[frame.step - 1].visibleBodyIds, shown: frame.shown })),
      events,
    };
  } finally {
    world.free();
  }
}
console.log(JSON.stringify(summaries, null, 2));
