import { auditMaterials, auditProgress, auditSchuttStep, stockSummary, WorkAudit } from "./schutt-audit.mjs";

function submit(world, edit) {
  switch (edit.kind) {
    case "structure-blast": world.submit_structure_blast(); break;
    case "house-wall-hole": world.submit_house_wall_hole(); break;
    case "remove-support": world.submit_support_group(edit.index); break;
    case "sphere": world.submit_sphere(...edit.cell, edit.radius, edit.impulse); break;
    case "cut":
    case "grenade": world.submit(edit.kind === "cut" ? 0 : 1, ...edit.cell); break;
    default: throw new Error(`Unknown edit ${edit.kind}`);
  }
}

function groundWork(rows) {
  let work = 0, discarded = 0, searchesStarted = 0, searchesDiscarded = 0, worstShare = 0;
  for (const row of rows) {
    const units = row.workUnits ?? row.work;
    if (![units, row.discardedUnits, row.searchesStarted, row.searchesDiscarded].every(
      value => Number.isSafeInteger(value) && value >= 0)) throw new Error("Missing ground work counters");
    work += units;
    discarded += row.discardedUnits;
    searchesStarted += row.searchesStarted;
    searchesDiscarded += row.searchesDiscarded;
    worstShare = Math.max(worstShare, units ? row.discardedUnits / units : 0);
  }
  return { work, discarded, searchesStarted, searchesDiscarded, discardedShare: work ? discarded / work : 0,
    maxScenarioDiscardedShare: worstShare, sleepAge: 0 };
}

function rubbleProbe(pkg, count) {
  const probe = new pkg.RubbleProbe(count);
  const limit = count === 10_000 ? 1200 : 2600;
  const steps = [];
  let looseMs = 0;
  try {
    for (let step = 1; step <= limit; step++) {
      const row = JSON.parse(probe.step());
      const counters = [row.packetCells, row.flightPackets, row.looseCells, row.looseActiveCells, row.workUnits,
        row.hops, row.moves, row.deposits, row.reflights, row.packetAgeSteps, row.emergencyDeposits];
      if (row.step !== step || typeof row.sourceFlying !== "boolean" ||
          !counters.every(n => Number.isSafeInteger(n) && n >= 0) || row.workUnits > 6000 ||
          !Number.isFinite(row.looseMs) || row.looseMs < 0 || !/^[0-9a-f]{16}$/.test(row.stateHash)) {
        throw new Error(`Invalid RubbleProbe row ${JSON.stringify(row)}`);
      }
      steps.push(row);
      looseMs += row.looseMs;
      if (step >= 60 && !row.sourceFlying && row.packetCells === 0 && row.flightPackets === 0 &&
          row.looseActiveCells === 0 && row.historyPending === false) break;
    }
    const last = steps.at(-1);
    const settled = !last.sourceFlying && last.packetCells === 0 && last.flightPackets === 0 &&
      last.looseActiveCells === 0 && last.historyPending === false && last.looseCells === count;
    const landing = marker => Number.isSafeInteger(marker) && marker >= 1 && marker <= last.step ? last.step - marker : null;
    const sinceLastSourceLanding = landing(last.lastSourceLandingStep);
    const sinceAnyLanding = landing(last.lastLandingStep);
    const stepBudget = count === 10_000 ? 300 : 1200;
    const timeBudgetMs = count === 10_000 ? 200 : 1600;
    const progress = groundWork([{ workUnits: steps.reduce((sum, row) => sum + row.workUnits, 0),
      discardedUnits: last.discardedSearchUnitsTotal, searchesStarted: last.searchesStartedTotal,
      searchesDiscarded: last.searchesDiscardedTotal }]);
    return {
      count, settled, sinceLastSourceLanding, sinceAnyLanding, looseMs, steps,
      progress, gateM: progress.maxScenarioDiscardedShare <= .1,
      maxPacketAgeSteps: Math.max(...steps.map(row => row.packetAgeSteps)),
      emergencyDeposits: last.emergencyDeposits,
      perCell: { deposits: last.deposits / count, hops: last.hops / count, moves: last.moves / count,
        reflights: last.reflights / count, workUnits: steps.reduce((sum, row) => sum + row.workUnits, 0) / count },
      gateD: settled && sinceLastSourceLanding !== null && sinceAnyLanding !== null &&
        sinceLastSourceLanding <= stepBudget && looseMs <= timeBudgetMs && last.deposits === count && last.reflights === 0,
      limits: { stepBudget, timeBudgetMs, sampleSteps: limit },
    };
  } finally {
    probe.free();
  }
}

function rubbleWorldProbe(pkg, kind) {
  const limit = { F: 4000, G: 121, H1: 250, H2: 35, I: 600 }[kind];
  if (!limit) throw new Error(`Unknown Schutt World fixture ${kind}`);
  const world = new pkg.RubbleWorldProbe(kind);
  const steps = [];
  let overload = 0, concurrent = false;
  const markerLosses = new Set();
  let maxSpeed = 0, bodyStartY = null, bodyMinY = null, awake = false;
  let releases = 0, returnStep = null;
  const releasedIds = [], transfers = [], errors = [];
  let settled = false;
  const warmupSteps = kind.startsWith("H") ? 1 : 0;
  try {
    for (let step = 1; step <= limit; step++) {
      const row = JSON.parse(world.step());
      const materialErrors = [...auditMaterials(row, steps[0]?.materialBalance, steps.at(-1)?.materialBalance), ...auditSchuttStep(row)];
      if (row.step !== step + warmupSteps || !/^[0-9a-f]{16}$/.test(row.stateHash) || row.workUnits > 6000 ||
          row.workUnits > row.workAvailableUnits) materialErrors.push("world step, state hash or work budget");
      if (materialErrors.length) errors.push({ step, errors: materialErrors });
      steps.push(row);
      const looseQuiet = row.particleCells === 0 && row.flightPackets === 0 && row.looseActiveCells === 0;
      if (kind === "F") {
        overload += row.overloadParticleCells;
        for (const loss of row.implicitLosses) {
          if (loss.materialId !== 7) continue;
          const [x, , z] = loss.positionM.map(coordinate => Math.floor(coordinate / 0.125));
          if (z < 320 || z > 440) continue;
          const site = x + "," + z;
          if (loss.reason !== "outsideWorldSide" || loss.bodyId !== 0 || loss.cellCount !== 1 || markerLosses.has(site)
              || x < 24 || x > 184 || (x - 24) % 40 || (z - 320) % 40) {
            errors.push({ step, errors: ["unexpected loss of an overload-fixture edit marker at " + site] });
          }
          markerLosses.add(site);
        }
        concurrent ||= row.overloadParticleCells > 0 && row.editsWaiting + row.editsInProgress > 0;
        if (row.editsOffered !== (step === 1 ? 20 : 0)) errors.push({ step, errors: ["unexpected offered edits"] });
        settled = overload >= 100_000 && row.releaseQueueLength === 0 && row.editsWaiting + row.editsInProgress === 0;
      } else if (kind === "G") {
        if (row.materialBalance?.[7]?.directRemoved.cells !== 0) errors.push({ step, errors: ["undercut removed the loose test cell"] });
        if (row.flightPackets !== 0) errors.push({ step, errors: ["short sag created a flight packet"] });
        settled = row.undercutSourceCleared === true && row.materialBalance[7].loose.cells === 1 && looseQuiet;
      } else if (kind === "I") {
        releases += row.releasedBodies;
        releasedIds.push(...row.newBodyIds);
        for (const transfer of row.returnTransfers) {
          transfers.push(transfer);
          returnStep ??= step;
          if (row.returnRubbleCells !== 75 || row.returnRubbleBodies !== 1) {
            errors.push({ step, errors: ["wrong rubble return stock"] });
          }
        }
        if (row.implicitLostCellsTotal !== 0) errors.push({ step, errors: ["loss in return fixture"] });
        settled = returnStep !== null && step >= returnStep + 120 && looseQuiet;
      } else {
        if (!Number.isFinite(row.initialBodyY) || typeof row.initialBodySleeping !== "boolean" ||
            !Number.isFinite(row.bodyY) || !Number.isFinite(row.bodySpeed) || typeof row.bodySleeping !== "boolean") {
          errors.push({ step, errors: ["missing or invalid body pose"] });
        } else {
          maxSpeed = Math.max(maxSpeed, row.bodySpeed);
          bodyStartY ??= row.initialBodyY;
          bodyMinY = Math.min(bodyMinY ?? row.bodyY, row.bodyY);
          awake ||= row.initialBodySleeping && !row.bodySleeping;
        }
        settled = kind === "H1" ? looseQuiet && row.looseCells === 5000
          : row.looseCells === 0 && awake && bodyStartY - bodyMinY > 0.04;
      }
      if (settled) break;
    }
    const last = steps.at(-1);
    const outcome = {
      F: () => concurrent && overload === 100_000 && last.materialBalance?.[1]?.directRemoved.cells === 20 &&
        last.materialBalance?.[7]?.directRemoved.cells === 0 && markerLosses.size === 20,
      G: () => last.materialBalance?.[7]?.loose.cells === 1,
      H1: () => maxSpeed <= 1,
      H2: () => awake && bodyStartY - bodyMinY > 0.04,
      I: () => releases === 1 && releasedIds.length === 1 && transfers.length === 1 &&
        transfers[0].bodyId === releasedIds[0] && transfers[0].beforeCells === 75 &&
        transfers[0].terrainCells === 0 && transfers[0].particleCells === 75 &&
        transfers[0].removedCells === 0 && last.bodyCount === 0,
    }[kind]();
    const progress = auditProgress(steps);
    return {
      steps, errors, settled, pass: settled && outcome && errors.length === 0,
      progress, gateM: progress !== null && progress.discardedShare <= .1 && progress.sleepAge <= 300,
      ...(kind === "F" ? { overload, concurrent, markerLossSites: [...markerLosses].sort() } : {}),
      ...(kind.startsWith("H") ? { maxSpeed, bodyStartY, bodyMinY, awake } : {}),
      ...(kind === "I" ? { releases, releasedIds, transfers, returnStep } : {}),
    };
  } finally {
    world.free();
  }
}

self.onmessage = async ({ data: { build, threads, jobs, bind, moduleDirectory, cityUrl } }) => {
  try {
    const url = moduleDirectory ?? `/wasm/${build}/`;
    const pkg = await import(url + "hestia_core.js");
    const response = await fetch(url + "hestia_core_bg.wasm");
    if (!response.ok) throw new Error(`WASM fetch failed: ${response.status}`);
    const bytes = await response.arrayBuffer();
    const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
    const wasmSha256 = Array.from(digest, byte => byte.toString(16).padStart(2, "0")).join("");
    const simd = !build.endsWith("scalar");
    const { memory } = await pkg.default({ module_or_path: bytes });
    let poolInitMs;
    if (threads) {
      const start = performance.now();
      await pkg.initThreadPool(threads);
      poolInitMs = performance.now() - start;
    }
    const cases = [];
    let city;
    for (const { name, replay, timing, stressLimit, fixedStep, audit, schutt,
      rubbleProbeCells, rubbleWorldCase, rubbleCase } of jobs) {
      if (rubbleProbeCells) {
        const probe = rubbleProbe(pkg, rubbleProbeCells);
        cases.push({ name, hash: probe.steps.at(-1).stateHash, probe });
        continue;
      }
      if (rubbleWorldCase) {
        const probe = rubbleWorldProbe(pkg, rubbleWorldCase);
        cases.push({ name, hash: probe.steps.at(-1).stateHash, probe });
        continue;
      }
      if (rubbleCase) {
        const probe = JSON.parse(pkg.rubble_cases(rubbleCase));
        if (!/^[0-9a-f]{16}$/.test(probe.stateHash) || typeof probe.pass !== "boolean") {
          throw new Error(`Invalid Schutt ${rubbleCase} result`);
        }
        probe.progress = groundWork(rubbleCase === "B" ? probe.workByScenario : probe.materials);
        probe.gateM = probe.progress.maxScenarioDiscardedShare <= .1;
        cases.push({ name, hash: probe.stateHash, probe });
        continue;
      }
      if (replay.terrain === "stadtblock" && !city) {
        const response = await fetch(cityUrl ?? "/city-block.bin");
        if (!response.ok) throw new Error(`City binary fetch failed: ${response.status}`);
        city = new Uint8Array(await response.arrayBuffer());
      }
      const world = replay.terrain === "stadtblock"
        ? pkg.World.voxel_scene(BigInt(replay.seed), city)
        : new pkg.World(BigInt(replay.seed), replay.terrainId, replay.haufenCount);
      try {
        if (stressLimit !== undefined) {
          if (stressLimit !== 480 && stressLimit !== 800) throw new Error("Unexpected stress admission limit");
          if (threads && !build.startsWith("stress-")) throw new Error("Stress limit requires the test artifact");
          const limits = JSON.parse(world.work_limits());
          world.configure_work(limits.workBudgetMs, limits.particleThreshold, stressLimit);
          if (JSON.parse(world.work_limits()).activeLimit !== stressLimit) throw new Error("Stress limit did not take effect");
        } else if (replay.workLimits) {
          const { workBudgetMs, particleThreshold, activeLimit } = replay.workLimits;
          world.configure_work(workBudgetMs, particleThreshold, activeLimit);
        }
        world.take_changes().free();
        const totalMs = [], physicsStepMs = [];
        const progress = audit && schutt ? new WorkAudit() : null;
        let next = 0, hash, fixedHash, balance, initialMaterial, awakePeak = 0, residentPeak = 0;
        const before = new Date().toISOString();
        for (let step = 1; step <= replay.endStep; step++) {
          while (replay.commands[next]?.step === step) submit(world, replay.commands[next++]);
          const report = world.step();
          if (timing || stressLimit || audit) {
            const parsed = JSON.parse(report);
            if (audit && schutt) {
              progress.add(parsed);
              const errors = [...auditMaterials(parsed, initialMaterial, balance?.materialBalance), ...auditSchuttStep(parsed, true)];
              if (parsed.step !== step || errors.length) {
                throw new Error(`${name}, step ${step}: ${errors.join("; ") || "wrong step"}`);
              }
              initialMaterial ??= parsed.materialBalance;
              balance = { initialCells: parsed.initialCells, ...stockSummary(parsed), materialBalance: parsed.materialBalance };
            } else if (audit) {
              const { initialCells, terrainCells, bodyCells, particleCells, directRemovedCellsTotal, unspawnedCells,
                implicitLostCellsTotal, initialMassKg, terrainMassKg, bodyMassKg, particleMassKg,
                directRemovedMassKg, unspawnedMassKg, implicitLostMassKg } = parsed;
              if (parsed.step !== step ||
                initialCells !== terrainCells + bodyCells + particleCells + directRemovedCellsTotal + unspawnedCells + implicitLostCellsTotal ||
                initialMassKg !== terrainMassKg + bodyMassKg + particleMassKg + directRemovedMassKg + unspawnedMassKg + implicitLostMassKg) {
                throw new Error(`${name}, step ${step}: invalid cell balance ${report}`);
              }
              balance = { initialCells, terrainCells, bodyCells, particleCells, directRemovedCellsTotal, unspawnedCells, implicitLostCellsTotal,
                initialMassKg, terrainMassKg, bodyMassKg, particleMassKg, directRemovedMassKg, unspawnedMassKg, implicitLostMassKg };
            }
            awakePeak = Math.max(awakePeak, parsed.activeBodiesBeforePhysics, parsed.activeBodies);
            residentPeak = Math.max(residentPeak, parsed.bodyCount);
            if (timing) {
              totalMs.push(parsed.totalMs);
              physicsStepMs.push(parsed.physicsStepMs);
            }
          }
          if (step === replay.endStep) hash = world.state_hash();
          if (step === fixedStep) fixedHash = hash ?? world.state_hash();
          // Schutt 1b samples every world with the product's per-step drain.
          // Earlier pressure measurements retain their original sampling schedule.
          if (schutt || !replay.probe) world.take_changes().free();
        }
        if (next !== replay.commands.length) throw new Error(`Unused inputs in ${name}`);
        const recording = bind && replay.format === "hestia-replay/1" ? {
          ...replay, wasmSha256, simd, threads, stateHash: hash, sceneVersion: world.scene_version(),
          materialVersion: world.material_version(), workLimits: JSON.parse(world.work_limits()),
        } : undefined;
        cases.push({ name, hash, fixedHash, balance, ...(progress && { progress: progress.result() }),
          start: before, end: new Date().toISOString(),
          memoryBytes: memory.buffer.byteLength, recording, ...(timing ? { totalMs, physicsStepMs, awakePeak, residentPeak } : {}),
          ...(stressLimit ? { stressLimit, awakePeak, residentPeak } : {}) });
      } finally {
        world.free();
      }
    }
    self.postMessage({ build, simd, wasmSha256, threads, poolInitMs, crossOriginIsolated: self.crossOriginIsolated, cases });
  } catch (error) {
    self.postMessage({ error: String(error.stack ?? error) });
  }
};
