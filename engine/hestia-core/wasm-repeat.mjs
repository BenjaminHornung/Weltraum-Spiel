import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";

const [variant, ...selected] = process.argv.slice(2);
assert.ok(["scalar", "simd"].includes(variant), "choose scalar or simd");
const simd = variant === "simd";
const buildingIds = { halle: 2, turm: 3, haus: 4 };
const centers = [
  [112, 51, 80], [184, 31, 136], [256, 31, 136], [328, 31, 136],
  [184, 31, 208], [256, 31, 208], [328, 31, 208],
  [184, 31, 280], [256, 31, 280], [328, 31, 280],
];
const directory = new URL(`../../apps/weltraum-browser/public/engine-v2/${variant}/`, import.meta.url);
const { default: init, World } = await import(new URL("hestia_core.js", directory));
const bytes = await readFile(new URL("hestia_core_bg.wasm", directory));
const wasmSha256 = createHash("sha256").update(bytes).digest("hex");
await init({ module_or_path: bytes });

function run(scenario, recording) {
  const spheres = scenario === "repeat-sphere";
  assert.ok(recording || spheres || Object.hasOwn(buildingIds, scenario), `unknown scenario ${scenario}`);
  const seed = recording?.seed ?? "17845293";
  const terrain = recording?.terrain ?? (spheres ? "sprengplatz" : scenario);
  const terrainId = recording?.terrainId ?? buildingIds[scenario] ?? 0;
  const haufenCount = recording?.haufenCount ?? 200;
  const commands = [];
  let cursor = 0;
  if (recording) {
    assert.equal(recording.format, "hestia-replay/1");
    assert.equal(recording.wasmSha256, wasmSha256, "WASM SHA-256 mismatch");
    if (recording.simd !== undefined) assert.equal(recording.simd, simd, "SIMD mismatch");
    assert.ok(Number.isSafeInteger(recording.endStep) && recording.endStep > 0);
  }
  const world = new World(BigInt(seed), terrainId, haufenCount);
  try {
    const sceneVersion = world.scene_version();
    const materialVersion = world.material_version();
    if (recording) {
      assert.equal(recording.sceneVersion, sceneVersion);
      assert.equal(recording.materialVersion, materialVersion);
      const { workBudgetMs, particleThreshold, activeLimit } = recording.workLimits;
      world.configure_work(workBudgetMs, particleThreshold, activeLimit);
    }
    const workLimits = JSON.parse(world.work_limits());
    world.take_changes().free();
    const reports = [];
    let longestStep;
    let stateHash;
    let above25 = 0;
    const steps = recording?.endStep ?? (spheres ? 3481 : scenario === "haus" ? 3600 : 1320);
    for (let step = 0; step < steps; step++) {
      const inputs = [];
      if (recording) {
        while (recording.commands[cursor]?.step === step + 1) inputs.push(recording.commands[cursor++]);
      } else if (spheres && step % 120 === 0 && centers[step / 120]) {
        inputs.push({ step: step + 1, kind: "sphere", cell: centers[step / 120], radius: 14, impulse: 2 });
      } else if (!spheres && step === 0) {
        inputs.push({ step: step + 1, kind: "structure-blast" });
      }
      for (const edit of inputs) {
        switch (edit.kind) {
          case "cut": world.submit(0, ...edit.cell); break;
          case "grenade": world.submit(1, ...edit.cell); break;
          case "sphere": world.submit_sphere(...edit.cell, edit.radius, edit.impulse); break;
          case "structure-blast": world.submit_structure_blast(); break;
          case "house-wall-hole": world.submit_house_wall_hole(); break;
          case "remove-support": world.submit_support_group(edit.index); break;
          default: throw new Error(`Unsupported edit: ${edit.kind}`);
        }
        commands.push(edit);
      }
      const report = JSON.parse(world.step());
      if (!longestStep || report.totalMs > longestStep.totalMs) {
        longestStep = report;
      }
      above25 += Number(report.totalMs > 25);
      assert.ok(report.maxTerrainPenetrationM <= 0.25,
        `${scenario} penetrated ${report.maxTerrainPenetrationM} m in step ${report.step}`);
      assert.equal(report.terrainCells + report.looseCells + report.bodyCells + report.particleCells +
        report.directRemovedCellsTotal + report.implicitLostCellsTotal + report.unspawnedCells,
        report.initialCells, `${scenario} cell balance at step ${step}`);
      assert.equal(report.terrainMassKg + report.looseMassKg + report.bodyMassKg + report.particleMassKg +
        report.directRemovedMassKg + report.implicitLostMassKg + report.unspawnedMassKg,
        report.initialMassKg, `${scenario} mass balance at step ${step}`);
      reports.push(Object.fromEntries(Object.entries(report).filter(([name]) => !name.endsWith("Ms"))));
      if (step + 1 === steps) stateHash = world.state_hash();
      world.take_changes().free();
    }
    const replay = { format: "hestia-replay/1", seed, terrain, terrainId, haufenCount, sceneVersion,
      materialVersion, workLimits, wasmSha256, simd, threads: 0, commands, endStep: steps, stateHash };
    if (recording) {
      assert.equal(cursor, recording.commands.length, "Unused or unordered replay commands");
      assert.deepEqual(replay, { ...recording, simd, threads: 0 }, "Replay differs from the recording");
    }
    return { stateHash, replay, reports, longestStep, above25 };
  } finally {
    world.free();
  }
}

if (selected[0] === "--replay") {
  const recording = JSON.parse(await readFile(selected[1], "utf8"));
  const result = run(recording.terrain, recording);
  console.log(JSON.stringify({ variant, endStep: recording.endStep, wasmSha256, stateHash: result.stateHash }));
  process.exit(0);
}

for (const scenario of selected.length ? selected : [...Object.keys(buildingIds), "repeat-sphere"]) {
  const first = run(scenario);
  const second = run(scenario, first.replay);
  for (let i = 0; i < first.reports.length; i++) {
    assert.deepEqual(first.reports[i], second.reports[i], `${scenario} differs at step ${i + 1}`);
  }
  assert.equal(first.stateHash, second.stateHash, `${scenario} end state differs`);
  const last = first.reports.at(-1);
  const sum = name => first.reports.reduce((total, report) => total + report[name], 0);
  const tail = first.reports.slice(-60);
  console.log(JSON.stringify({
    variant, scenario, identicalRuns: 2, stateHash: first.stateHash, replay: first.replay,
    bodyCount: last.bodyCount, bodiesCreated: sum("newBodies"), impactFragments: sum("impactBodyFragments"),
    particleGroups: sum("particles"), returnedBodies: sum("returnedBodies"),
    fragmentCells: last.fragmentCellsTotal, fragmentParticleCells: last.fragmentParticleCellsTotal,
    pendingFragments: last.releaseQueueLength,
    pendingChanges: last.generationPending + last.connectivityPending + last.impactPending,
    maxTerrainPenetrationM: Math.max(...first.reports.map(report => report.maxTerrainPenetrationM)),
    maxPhysicsSubsteps: Math.max(...first.reports.map(report => report.physicsSubsteps)),
    lastPoseChangeStep: first.reports.findLast(report => report.maxPoseDeltaMmPerSecond > 1)?.step ?? 0,
    restQuietWindowEndStep: last.restQuietWindowEndStep,
    restSettledStep: last.restSettledStep,
    restStableSteps: last.restStableSteps,
    retirementWakeWaves: last.retirementWakeWaves,
    restRetainedLargeBodies: last.restRetainedLargeBodies,
    restRetainedGeometryBodies: last.restRetainedGeometryBodies,
    longestStepMs: first.longestStep.totalMs, stepsAbove25Ms: first.above25,
    longestStepPhysicsMs: first.longestStep.physicsMs,
    releaseWaitMaxSteps: last.releaseWaitMaxSteps,
    finalSecondPoseDeltaMmPerSecond: Math.max(...tail.map(report => report.maxPoseDeltaMmPerSecond)),
    finalSecondQuietAwake: Math.max(...tail.map(report => report.quietAwakeBodies)),
    finalSecondBlockChanges: tail.reduce((total, report) => total + report.changedTerrainBlocks, 0),
  }));
}
