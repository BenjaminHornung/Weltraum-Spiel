import { readFile, stat } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { gunzipSync } from "node:zlib";

const [output, format] = process.argv.slice(2);
if (!output || (format !== undefined && format !== "--json" && format !== "--csv")) {
  throw new Error("Usage: node harte-grenzen-report.mjs <candidate-evidence-directory> [--json|--csv]");
}
const folder = resolve(output);
const profile = process.env.HESTIA_LIMITS_PROFILE ?? "candidate";
const pilot = profile === "pilot";
const followup = profile === "nacharbeit" || pilot;
const simdOnly = profile === "nacharbeit" && process.env.HESTIA_LIMITS_MATRIX_STAGE === "simd6";
const workProbe = profile === "arbeit";
const clockProbe = profile === "uhrprobe";
const baseFolder = followup ? resolve(folder, "../../performance/abnahme-rx") : join(dirname(folder), "base-rx");
const required = clockProbe ? ["F4", "hall-spheres"] : ["F1", "F2", "F3", "F4", "F5", "F6", "hall-spheres", "hall-roof-cuts", "sphere-burst",
  followup || workProbe ? "hall-roof" : "haufen800"];
const cutControlId = "hall-roof-cuts-control";
const extraFixtures = workProbe || clockProbe ? [] : pilot || simdOnly ? [cutControlId] :
  followup ? ["haufen800", cutControlId] : ["hall-roof"];
const fixtureNames = [...required, ...extraFixtures];
const timings = ["F4", "hall-spheres", "hall-roof-cuts"];
const lanes = clockProbe ? ["simd-0t"] : workProbe || pilot || simdOnly ? ["simd-6t"] : followup ? ["scalar-0t", "simd-0t", "simd-6t"] :
  ["scalar-0t", "simd-0t", "scalar-6t", "simd-6t"];
const repeats = workProbe || pilot || clockProbe ? [1] : [1, 2, 3];
const read = file => readFile(file, "utf8").catch(error => {
  if (error.code !== "ENOENT") throw error;
});
const json = async file => {
  const contents = await read(file);
  return contents === undefined ? undefined : JSON.parse(contents);
};
const host = ((await read(join(folder, simdOnly ? "host-simd6/host.jsonl" : "host.jsonl"))) ?? "")
  .split(/\r?\n/).filter(Boolean).map(line => JSON.parse(line));
const max = values => values.length ? Math.max(...values) : null;
const sum = values => values.reduce((total, value) => total + value, 0);
const comparison = (run, baseline) => baseline === null || run === null ? null : run - baseline;
function ranks(values) {
  if (!values.length) return null;
  const sorted = [...values].sort((a, b) => a - b);
  return { p50: sorted[Math.ceil(sorted.length * 0.5) - 1], p99: sorted[Math.ceil(sorted.length * 0.99) - 1] };
}
const newWorkWindow = () => ({ firstStep: null, lastStep: null, units: 0, ms: 0 });
const inclusiveTimers = new Set(["totalMs", "physicsMs", "physicsStepMs", "physicsReserveMs"]);
async function stepMeasurements(raw, expectedStepCount, fullColliderUnits) {
  const { steps } = JSON.parse(gunzipSync(await readFile(join(folder, raw))));
  if (steps.length !== expectedStepCount) throw new Error(`${raw}: collider billing step count mismatch`);
  const totals = { steps: steps.length, fullColliderUnits, activeSteps: 0, colliderUnits: 0, returnUnits: 0, workUnits: 0,
    operations: 0, fullOperations: 0, maxColliderUnits: 0, firstFull: null, firstFullAt3000: null, violations: [] };
  const nonRapierResidual = { peak: null, stepsOver8: 0, overruns: [], g2Overruns: [] };
  const workByKind = Object.create(null);
  let unclassifiedWorkUnits = 0;
  const detachedCounts = { exactPartPeak: 0, upperPartBoundPeak: 0, violations: [] };
  for (const [index, { report }] of steps.entries()) {
    const { step, workAvailableUnits, workUnits, returnWorkUnits, returnColliderWorkUnits: colliderUnits,
      returnColliderOperations: operations, returnColliderFullOperations: fullOperations } = report;
    if (followup) {
      const { detachedWaitingCells: cells, detachedWaitingParts: parts, detachedWaitingCountsExact: exact } = report;
      if (![cells, parts, report.oldestDetachedWaitSteps, report.oldestBodyImpactWaitSteps, report.completedPlanAgeSteps,
        report.oldestPlanWaitSteps, report.releaseWaitMaxSteps].every(value => Number.isSafeInteger(value) && value >= 0) ||
        typeof exact !== "boolean" || (exact && parts > cells) || cells > report.terrainCells) {
        detachedCounts.violations.push(step);
      }
      if (exact) detachedCounts.exactPartPeak = Math.max(detachedCounts.exactPartPeak, parts);
      else detachedCounts.upperPartBoundPeak = Math.max(detachedCounts.upperPartBoundPeak, parts);
    }
    const residualMs = report.totalMs - report.physicsMs;
    if (!Number.isFinite(residualMs)) throw new Error(`${raw}: invalid residual at step ${step}`);
    nonRapierResidual.stepsOver8 += Number(residualMs > 8);
    const setsPeak = !nonRapierResidual.peak || residualMs > nonRapierResidual.peak.residualMs;
    if (setsPeak || residualMs > 16.7 || (followup && residualMs > 8)) {
      const [phase, phaseMs] = Object.entries(report)
        .filter(([name, ms]) => name.endsWith("Ms") && !inclusiveTimers.has(name) && Number.isFinite(ms))
        .sort((a, b) => b[1] - a[1])[0] ?? [null, null];
      const measurement = { step, residualMs, totalMs: report.totalMs, physicsMs: report.physicsMs, phase, phaseMs };
      if (setsPeak) nonRapierResidual.peak = measurement;
      if (residualMs > 16.7) nonRapierResidual.overruns.push(measurement);
      if (followup && residualMs > 8) {
        const topKinds = Object.entries(report.workByKind ?? {}).sort((a, b) => b[1].ms - a[1].ms)
          .slice(0, 3).map(([kind, work]) => ({ kind, ...work }));
        nonRapierResidual.g2Overruns.push({ ...measurement, workUnits, workAvailableUnits,
          awakeBodies: report.activeBodiesBeforePhysics, detachedWaitingCells: report.detachedWaitingCells, topKinds });
      }
    }
    if (step !== index + 1 || ![workUnits, returnWorkUnits, colliderUnits, operations, fullOperations]
      .every(value => Number.isSafeInteger(value) && value >= 0)) {
      totals.violations.push(index + 1);
      continue;
    }
    if (fullOperations > operations || fullColliderUnits * fullOperations > colliderUnits ||
      colliderUnits > returnWorkUnits || returnWorkUnits > workUnits) totals.violations.push(step);
    totals.activeSteps += Number(colliderUnits > 0);
    totals.colliderUnits += colliderUnits;
    totals.returnUnits += returnWorkUnits;
    totals.workUnits += workUnits;
    totals.operations += operations;
    totals.fullOperations += fullOperations;
    totals.maxColliderUnits = Math.max(totals.maxColliderUnits, colliderUnits);
    if (fullOperations > 0) {
      const sample = { step, workAvailableUnits, workUnits, returnWorkUnits, colliderUnits, operations, fullOperations };
      totals.firstFull ??= sample;
      if (workAvailableUnits === 3000) totals.firstFullAt3000 ??= sample;
    }
    if (report.workByKind) {
      if (!Number.isSafeInteger(report.unclassifiedWorkUnits) || report.unclassifiedWorkUnits < 0 ||
        Object.values(report.workByKind).reduce((total, sample) => total + sample.units, report.unclassifiedWorkUnits) !== workUnits) {
        throw new Error(`${raw}: work-kind partition does not match total at step ${step}`);
      }
      unclassifiedWorkUnits += report.unclassifiedWorkUnits;
    }
    for (const [kind, { units, ms }] of Object.entries(report.workByKind ?? {})) {
      if (!Number.isSafeInteger(units) || units < 0 || !Number.isFinite(ms) || ms < 0) {
        throw new Error(`${raw}: invalid work kind ${kind} at step ${step}`);
      }
      const sample = workByKind[kind] ??= { observables: 0, chargedSteps: 0, zeroTimedChargedSteps: 0,
        units: 0, ms: 0, chargedMs: 0, maxMs: 0, activeStepTimes: [], activeStepRates: [],
        windows: [], tail: newWorkWindow() };
      sample.observables++;
      sample.ms += ms;
      sample.maxMs = Math.max(sample.maxMs, ms);
      if (units > 0) {
        sample.chargedSteps++;
        sample.zeroTimedChargedSteps += Number(ms === 0);
        sample.units += units;
        sample.chargedMs += ms;
        sample.activeStepTimes.push(ms);
        sample.activeStepRates.push(1000 * ms / units);
      }
      if (units > 0 || ms > 0) {
        sample.tail.firstStep ??= step;
        sample.tail.lastStep = step;
        sample.tail.units += units;
        sample.tail.ms += ms;
      }
      if (sample.tail.units >= 1000) {
        sample.windows.push({ ...sample.tail, msPer1000Units: 1000 * sample.tail.ms / sample.tail.units });
        sample.tail = newWorkWindow();
      }
    }
  }
  for (const sample of Object.values(workByKind)) {
    sample.chargedStepMs = ranks(sample.activeStepTimes);
    sample.chargedStepMsPer1000Units = ranks(sample.activeStepRates);
    sample.windowMsPer1000Units = ranks(sample.windows.map(window => window.msPer1000Units));
    delete sample.activeStepTimes;
    delete sample.activeStepRates;
  }
  return { returnCollider: totals, nonRapierResidual, workByKind, detachedCounts: followup ? detachedCounts : undefined,
    unclassifiedWorkUnits: Object.keys(workByKind).length ? unclassifiedWorkUnits : undefined };
}
const namedPhases = ["directEditsMs", "damageMs", "releaseMs", "releasePrepareMs", "returnMs",
  "impactBodyPlanningMs", "impactBodyTransferMs", "physicsStepMs"];
const physicsFields = new Set(["physicsMs", "physicsStepMs", "physicsSweepMs", "physicsReserveMs",
  "impactObservationMs", "penetrationCheckMs"]);
function largestNamedPhase(phases) {
  const largest = namedPhases.reduce((winner, name) => (phases[name] ?? 0) > winner.ms
    ? { name, ms: phases[name] } : winner, { name: "unaccounted", ms: 0 });
  return largest;
}
const runList = [];
const missing = [];
const longStepRows = [];

for (const fixture of fixtureNames) {
  for (const lane of lanes) {
    if (fixture === cutControlId && lane !== "simd-6t") continue;
    for (const repeat of repeats) {
      const path = `${fixture}/${lane}-${repeat}.json`;
      const raw = `${fixture}/${lane}-${repeat}.steps.json.gz`;
      const report = await json(join(folder, path));
      if (!report) {
        if (required.includes(fixture) || followup) missing.push({ fixture, lane, repeat });
        continue;
      }
      if (report.fixture !== fixture || report.lane !== lane || report.repeat !== repeat ||
        ((followup || workProbe || clockProbe) && report.profile !== profile)) {
        throw new Error(`${path}: report identity mismatch`);
      }
      if (!(await stat(join(folder, raw))).isFile()) throw new Error(`${raw}: expected raw step file`);
      const samples = host.filter(sample => new Date(sample.start) < new Date(report.finishedAt)
        && new Date(sample.end) > new Date(report.begin));
      const foreign = samples.map(sample => sample.backgroundCpuPercent);
      const fixed = report.fixedReplay && { step: report.fixedReplay.endStep, hash: report.fixedReplay.stateHash };
      const end = report.endReplay && { step: report.endReplay.endStep, hash: report.endReplay.stateHash };
      const coreOk = report.visible && report.crossOriginIsolated && report.adapter?.device === "0x744c"
        && report.adapter.isFallbackAdapter === false && report.adapter.timestampQuery === true
        && report.core?.simd === lane.startsWith("simd") && report.core.threads === Number(lane.at(-2))
        && report.expectedWasmSha256 === report.endReplay?.wasmSha256;
      const stepCount = report.timing?.steps ?? end?.step ?? null;
      const returnColliderFullUnits = report.returnColliderFullUnits ?? (followup ? undefined : 650);
      if (!Number.isSafeInteger(returnColliderFullUnits) || returnColliderFullUnits <= 0) {
        throw new Error(`${path}: missing or invalid return-collider price`);
      }
      const { returnCollider, nonRapierResidual, workByKind, unclassifiedWorkUnits, detachedCounts } = format !== "--csv" && report.profile !== "base" &&
        Array.isArray(report.colliderUnitViolations)
        ? await stepMeasurements(raw, stepCount, returnColliderFullUnits) : {};
      if (returnCollider && JSON.stringify(returnCollider.violations) !== JSON.stringify(report.colliderUnitViolations)) {
        throw new Error(`${path}: step and run collider billing checks disagree`);
      }
      if (format === "--csv") {
        for (const { step, totalMs, phases } of report.longSteps) {
          longStepRows.push({ fixture, lane, repeat, step, totalMs, ...phases });
        }
      }
      const history = report.waitHistory && detachedCounts ? {
        ...report.waitHistory,
        peakDetachedParts: detachedCounts.exactPartPeak,
        peakDetachedPartsUpperBound: detachedCounts.upperPartBoundPeak,
        errors: detachedCounts.violations,
        capturedErrors: report.waitHistory.errors,
      } : report.waitHistory;
      const gateMeasures = report.gateMeasures && history ? {
        ...report.gateMeasures,
        c: (history.errors?.length ?? 0) === 0 &&
          Math.max(history.maxDetachedAge, history.maxPublishedAge, history.maxPlanAge, history.maxBodyImpactAge) <= 300 &&
          (fixture !== "hall-spheres" || (history.endCountsExact === true && history.endDetachedParts <= 200)),
      } : report.gateMeasures;
      runList.push({
        fixture, lane, repeat, path, raw, fixed, end, coreOk, wasmSha256: report.endReplay?.wasmSha256,
        chrome: report.chrome, gpuSamples: (report.timing?.gpuFrames ?? 0) - (report.timing?.missingGpuFrames ?? 0),
        timingError: report.timingError ?? null, phaseErrors: report.phaseErrors,
        stepCount, returnCollider, nonRapierResidual, workByKind, unclassifiedWorkUnits,
        maxMs: report.timing?.coreMs?.max ?? null, phaseMax: report.phaseMax,
        worst60: report.timing?.worstSimulatedSecond ?? null,
        worstAverageMs: report.worstAverageMs, longSteps: report.longSteps.map(({ step, totalMs, phases }) =>
          ({ step, totalMs, largestNamedPhase: largestNamedPhase(phases) })),
        maxWorkUnits: report.workUnitsMax, unitViolations: report.unitViolations.length,
        balanceViolations: report.violations.length, lossProtocolErrors: report.lossProtocolErrors?.length ?? null,
        eventsCells: report.eventCells ?? 0, eventsMassKg: report.eventMassKg ?? 0,
        cellAndMassBalanceOk: report.checks.cellAndMassBalance, workBudgetOk: report.checks.workBudget,
        editAdmission: report.editAdmission, effectSteps: report.effectSteps, peakPendingImpactCells: report.peakPendingImpactCells,
        peakAwakeBodies: report.peakAwakeBodies, peakResidentBodies: report.peakResidentBodies,
        spawnedHaufenBodies: report.spawnedHaufenBodies,
        firstMovement: report.firstMovement,
        gateMeasures, waitHistory: history, physicsAfterRelease: report.physicsAfterRelease,
        capturedGateMeasures: gateMeasures?.c !== report.gateMeasures?.c ? report.gateMeasures : undefined,
        separation: report.separation,
        theoreticalTimeFactor: report.theoreticalTimeFactor, liveTimeScale: report.liveTimeScale,
        liveCheckpoints: report.liveCheckpoints, liveF4Extension: report.liveF4Extension,
        firstMovementDelaySteps: report.firstMovementDelaySteps, particleFractionFixed: report.particleFractionFixed,
        particleFractionEnd: report.particleFractionEnd, g2: report.checks.worstAverageLe8,
        hostSamples: samples.length, hostMaxBackgroundPercent: max(foreign),
        hostLoadOver15: foreign.length ? max(foreign) > 15 : null,
        hostMeanBackgroundPercent: foreign.length ? sum(foreign) / foreign.length : null,
      });
    }
  }
}

if (format === "--csv") {
  const firstColumns = ["fixture", "lane", "repeat", "step", "totalMs"];
  const phaseColumns = [...new Set(longStepRows.flatMap(row =>
    Object.keys(row).filter(field => !firstColumns.includes(field))))].sort();
  const columns = [...firstColumns, ...phaseColumns];
  const cell = value => {
    const text = value === undefined || value === null ? "" : String(value);
    return /[",\r\n]/.test(text) ? '"' + text.replaceAll('"', '""') + '"' : text;
  };
  console.log([columns.join(","), ...longStepRows.map(row => columns.map(field => cell(row[field])).join(","))].join("\n"));
  process.exit(0);
}

const groups = [];
for (const fixture of fixtureNames) {
  for (const lane of lanes) {
    const runs = runList.filter(run => run.fixture === fixture && run.lane === lane);
    if (!runs.length) continue;
    const fixedRepeatable = runs.length < 2 ? null : new Set(runs.map(run => JSON.stringify(run.fixed))).size === 1;
    const sameEndSteps = runs.length > 1 && new Set(runs.map(run => run.end?.step)).size === 1;
    const variableLiveEnd = runs.length > 1 && !sameEndSteps && runs.some(run => run.liveF4Extension);
    groups.push({
      fixture, lane, runs: runs.map(run => run.repeat),
      validatedLiveRun: runs.every(run => run.coreOk && run.gpuSamples > 0),
      maxMs: max(runs.map(run => run.maxMs).filter(Number.isFinite)),
      worstAverageMs: max(runs.map(run => run.worstAverageMs).filter(Number.isFinite)),
      longSteps: sum(runs.map(run => run.longSteps.length)),
      checkedSteps: sum(runs.map(run => run.stepCount ?? 0)),
      unitViolations: sum(runs.map(run => run.unitViolations)),
      balanceViolations: sum(runs.map(run => run.balanceViolations)),
      lossProtocolErrors: sum(runs.map(run => run.lossProtocolErrors ?? 0)),
      explicitLossEventCells: sum(runs.map(run => run.eventsCells)),
      maxWorkUnits: max(runs.map(run => run.maxWorkUnits)),
      g2: lane !== "simd-6t" ? null : followup && required.includes(fixture) ? runs.map(run => run.gateMeasures?.g2 ?? null)
        : timings.includes(fixture) ? runs.map(run => run.g2) : null,
      workBudgetOk: runs.every(run => run.workBudgetOk),
      balanceOk: runs.every(run => run.cellAndMassBalanceOk),
      repeatableFixedHashes: fixedRepeatable,
      repeatableFixedAndEndHashes: runs.length < 2 ? null : variableLiveEnd ? (fixedRepeatable === false ? false : null)
        : new Set(runs.map(run => JSON.stringify([run.fixed, run.end]))).size === 1,
      variableLiveEnd,
      hostMaxBackgroundPercent: max(runs.map(run => run.hostMaxBackgroundPercent).filter(Number.isFinite)),
      hostGaps: runs.filter(run => !run.hostSamples).map(run => run.repeat),
    });
  }
}

const comparisons = [];
for (const fixture of workProbe ? [] : ["F4", "hall-spheres", "hall-roof"]) {
  const baseline = await json(join(baseFolder, fixture, "simd-6t-1.json"));
  if (!baseline) continue;
  for (const run of runList.filter(row => row.fixture === fixture && row.lane === "simd-6t")) {
    comparisons.push({
      fixture, repeat: run.repeat, firstMovementBase: baseline.firstMovement, firstMovementCandidate: run.firstMovement,
      firstMovementShift: comparison(run.firstMovementDelaySteps, baseline.firstMovementDelaySteps),
      fixed: {
        baselineStep: baseline.fixedReplay.endStep, candidateStep: run.fixed?.step,
        baseline: baseline.particleFractionFixed, candidate: run.particleFractionFixed,
      },
      end: {
        baselineStep: baseline.endReplay.endStep, candidateStep: run.end?.step,
        baseline: baseline.particleFractionEnd, candidate: run.particleFractionEnd,
      },
    });
  }
}

const separationChecks = followup ? runList.filter(run => run.fixture === "hall-roof-cuts" && run.lane === "simd-6t")
  .map(run => {
    const control = runList.find(row => row.fixture === cutControlId && row.repeat === run.repeat && row.lane === run.lane);
    const controlEvidence = control?.separation;
    const fullEvidence = run.separation;
    const samePrefix = controlEvidence && fullEvidence && control.wasmSha256 === run.wasmSha256 &&
      control.editAdmission?.external === fullEvidence.offeredAt &&
      controlEvidence.offeredAt === fullEvidence.offeredAt &&
      JSON.stringify(controlEvidence.cut) === JSON.stringify(fullEvidence.cut);
    const proof = Boolean(samePrefix && controlEvidence.initiallyOccupied && controlEvidence.committedAt !== null &&
      controlEvidence.committedAt >= controlEvidence.offeredAt && controlEvidence.firstTerrainRelease !== null &&
      controlEvidence.firstTerrainRelease >= controlEvidence.committedAt && controlEvidence.firstReleasedCells > 0);
    return {
      repeat: run.repeat, runPath: run.path, controlPath: control?.path, controlHostMax: control?.hostMaxBackgroundPercent,
      full: fullEvidence, control: controlEvidence, passed: control ? proof && run.gateMeasures?.b === true : null,
    };
  }) : undefined;
const result = {
  requiredRuns: required.length * lanes.length * repeats.length,
  completedRequiredRuns: runList.filter(run => required.includes(run.fixture)).length,
  completedGateRuns: followup ? runList.filter(run => required.includes(run.fixture) && run.lane === "simd-6t").length : undefined,
  foreignLoadOver15Runs: runList.filter(run => run.hostLoadOver15).length,
  missing, groups, runs: runList, comparisons, separationChecks,
};
const phaseTotals = new Map();
const phasePeaksOutsidePhysics = new Map();
for (const run of runList) {
  for (const [phase, ms] of Object.entries(run.phaseMax ?? {})) {
    if (physicsFields.has(phase) || !Number.isFinite(ms)) continue;
    if (ms > (phasePeaksOutsidePhysics.get(phase)?.ms ?? -1)) {
      phasePeaksOutsidePhysics.set(phase, { phase, ms, fixture: run.fixture, lane: run.lane, repeat: run.repeat, path: run.path });
    }
  }
  for (const step of run.longSteps) {
    const { name, ms } = step.largestNamedPhase;
    const totals = phaseTotals.get(name) ?? { phase: name, steps: 0, coreMaxMs: 0, namedPhaseMaxMs: 0 };
    totals.steps++;
    totals.coreMaxMs = Math.max(totals.coreMaxMs, step.totalMs);
    totals.namedPhaseMaxMs = Math.max(totals.namedPhaseMaxMs, ms);
    phaseTotals.set(name, totals);
  }
}
const overrunPhases = [...phaseTotals.values()].sort((a, b) => b.steps - a.steps);
const nonPhysicsPeaks = [...phasePeaksOutsidePhysics.values()].sort((a, b) => b.ms - a.ms);
const colliderRuns = runList.filter(run => run.returnCollider);
const returnColliderTotals = colliderRuns.length ? {
  runs: colliderRuns.length,
  fullColliderPrices: [...new Set(colliderRuns.map(run => run.returnCollider.fullColliderUnits))],
  ...Object.fromEntries(["steps", "activeSteps", "colliderUnits", "returnUnits", "workUnits", "operations", "fullOperations"]
    .map(field => [field, sum(colliderRuns.map(run => run.returnCollider[field]))])),
  violations: sum(colliderRuns.map(run => run.returnCollider.violations.length)),
  maxColliderUnits: max(colliderRuns.map(run => run.returnCollider.maxColliderUnits)),
} : undefined;
const residualScopes = followup ? [
  { cases: "SIMD6-Pflichtläufe", accepts: run => required.includes(run.fixture) && run.lane === "simd-6t" },
  { cases: "Serielle Vergleichsläufe", accepts: run => required.includes(run.fixture) && run.lane.endsWith("0t") },
  { cases: "B-Kontrolle und Haufen-Uhrläufe", accepts: run => !required.includes(run.fixture) },
] : [
  { cases: clockProbe ? "Technikprobe" : "Pflichtläufe", accepts: run => required.includes(run.fixture) },
  { cases: "Zusätzliche Läufe", accepts: run => !required.includes(run.fixture) },
];
const nonRapierResiduals = residualScopes.map(({ cases, accepts }) => ({ cases, runs: colliderRuns.filter(accepts) }))
  .filter(group => group.runs.length).map(({ cases, runs }) => {
  const rows = runs.map(run => ({
    fixture: run.fixture, lane: run.lane, repeat: run.repeat, path: run.path, ...run.nonRapierResidual.peak,
  }));
  return {
    cases, steps: sum(runs.map(run => run.stepCount)),
    overruns: sum(runs.map(run => run.nonRapierResidual.overruns.length)),
    peak: rows.sort((a, b) => b.residualMs - a.residualMs)[0],
  };
});
const workByLane = Object.create(null);
const workWindowRates = Object.create(null);
for (const run of runList.filter(run => required.includes(run.fixture))) {
  for (const [kind, raw] of Object.entries(run.workByKind ?? {})) {
    const kinds = workByLane[run.lane] ??= Object.create(null);
    const totals = kinds[kind] ??= { observables: 0, chargedSteps: 0, zeroTimedChargedSteps: 0,
      units: 0, ms: 0, chargedMs: 0, maxMs: 0, windows: 0, excludedTailUnits: 0, excludedTailMs: 0 };
    for (const field of Object.keys(totals)) {
      if (field === "windows" || field === "excludedTailUnits" || field === "excludedTailMs") continue;
      totals[field] = field === "maxMs" ? Math.max(totals[field], raw[field]) : totals[field] + raw[field];
    }
    totals.windows += raw.windows.length;
    totals.excludedTailUnits += raw.tail.units;
    totals.excludedTailMs += raw.tail.ms;
    const laneRates = workWindowRates[run.lane] ??= Object.create(null);
    const rates = laneRates[kind] ??= [];
    for (const window of raw.windows) rates.push(window.msPer1000Units);
  }
}
for (const [lane, kinds] of Object.entries(workByLane)) {
  for (const [kind, totals] of Object.entries(kinds)) {
    const distribution = ranks(workWindowRates[lane][kind]);
    totals.windowMsPer1000Units = distribution;
    totals.aWindowGoal = followup && lane === "simd-6t" && distribution ?
      distribution.p50 >= 0.6 && distribution.p50 <= 1.2 && distribution.p99 <= 2 : null;
  }
}
if (format === "--json") {
  console.log(JSON.stringify({ ...result, overrunPhases, nonPhysicsPeaks, returnColliderTotals, nonRapierResiduals, workByLane }, null, 2));
  process.exit(0);
}

const decimal = value => value === null || value === undefined ? "–" : value.toFixed(3);
const percent = value => value === null || value === undefined ? "–" : `${(100 * value).toFixed(4)} %`;
const pass = value => value === null || value === undefined ? "–" : value ? "PASS" : "FAIL";
const lines = [
  "# Auswertung der sichtbaren Chrome-Läufe",
  "",
  followup ? `${result.completedGateRuns}/${required.length * repeats.length} SIMD6-Pflichtläufe mit Rohdaten.`
    : `${result.completedRequiredRuns}/${result.requiredRuns} Bezugsläufe mit Rohdaten.`,
  `Ein Strich kennzeichnet einen fehlenden oder nicht einschlägigen Wert. Die Fremdlast ist der höchste überlappende Host-Messwert. Bei ${result.foreignLoadOver15Runs} von ${runList.length} Läufen wurde der Wert von 15 Prozent überschritten.`,
  "",
  "| Fall | Bauart | Läufe | Schritte | Kern-Max. ms | Höchstes 60er-Mittel ms | >16,7 ms | G2 je Lauf | Budget / Max. Einheiten | Bilanz / Ereigniszellen | Fremdlast max. % | Hashwiederholung |",
  "|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|",
];
for (const group of groups.filter(group => !followup || (group.lane === "simd-6t" && required.includes(group.fixture)))) {
  const runs = runList.filter(run => run.fixture === group.fixture && run.lane === group.lane);
  const links = runs.map(run => `[${run.repeat}](${run.path})`).join(", ");
  const g2 = group.g2 ? group.g2.map(pass).join(", ") : "–";
  lines.push(`| ${group.fixture} | ${group.lane} | ${links} | ${group.checkedSteps} | ${decimal(group.maxMs)} | ${decimal(group.worstAverageMs)} | ${group.longSteps} | ${g2} | ${pass(group.workBudgetOk)} / ${group.maxWorkUnits ?? "–"} | ${pass(group.balanceOk)} / ${group.explicitLossEventCells} | ${decimal(group.hostMaxBackgroundPercent)}${group.hostMaxBackgroundPercent > 15 ? " (>15 %)" : ""} | ${pass(group.repeatableFixedAndEndHashes)} |`);
}

if (followup) {
  lines.push("", "## Nacharbeit G1–G5 und G9 je SIMD6-Pflichtlauf", "",
    "G1 begrenzt den gesamten Schritt auf 16,7 ms. G2 begrenzt jeden Zeitrest nach Abzug der Rapier-Zeit auf 8 ms. G3 begrenzt das höchste 60er-Mittel auf 8 ms. G4 zeigt die Einzelmaße B–E weiter unten. Die Fremdlast wird je Lauf ausgewiesen.",
    "",
    "| Fall und Lauf | G1 | G2 / Restmax. (ms) / Restschritte >8 | G3 / 60er-Mittel (ms) | G5 Arbeitsgrenze und Bilanz | G9 Fremdlastmax. |",
    "|---|---|---|---|---|---|");
  for (const run of runList.filter(run => required.includes(run.fixture) && run.lane === "simd-6t")) {
    const gates = run.gateMeasures;
    const residual = run.nonRapierResidual;
    lines.push(`| [${run.fixture} ${run.repeat}](${run.path}) | ${pass(gates?.g1)} | ${pass(gates?.g2)} / ${decimal(residual?.peak.residualMs)} / ${residual?.stepsOver8 ?? "–"} | ${pass(gates?.g3)} / ${decimal(run.worstAverageMs)} | ${pass(run.workBudgetOk && run.cellAndMassBalanceOk)} | ${decimal(run.hostMaxBackgroundPercent)} %${run.hostLoadOver15 ? " (>15 %)" : ""} |`);
  }

  lines.push("", "## B · Trennschnitt und Kontrollpräfix", "",
    "Das volle Angebot enthält 600 Schnitte. Die Kontrolle wiederholt exakt dasselbe Präfix bis einschließlich Trennschnitt 112 und bietet danach keine weiteren Schnitte an. Die Übernahme stammt aus dem Belegungsbit der Schnittmitte in der Veröffentlichung des Produkt-Workers. Als erste Ablösung zählt der erste Wechsel von Gelände in den Fragmentbestand. Die Grenze von 120 Schritten gilt ab dem Angebot.",
    "",
    "| Lauf | B | Voller Lauf Angebot / Übernahme / Ablösung | Differenz Angebot / Übernahme (Schritte) | Kontrolle Angebot / Übernahme / Ablösung | Differenz Kontrolle Angebot / Übernahme | Fremdlast Kontrolle |",
    "|---|---|---|---|---|---|---|");
  const cut = evidence => evidence ? [evidence.offeredAt, evidence.committedAt, evidence.firstTerrainRelease]
    .map(step => step ?? "–").join(" / ") : "–";
  const deltas = evidence => evidence?.firstTerrainRelease != null ? [
    evidence.firstTerrainRelease - evidence.offeredAt,
    evidence.committedAt == null ? "–" : evidence.firstTerrainRelease - evidence.committedAt,
  ].join(" / ") : "–";
  for (const row of separationChecks) {
    const control = row.controlPath ? `[Kontrolle](${row.controlPath})` : "Kontrolle fehlt";
    lines.push(`| [Lauf ${row.repeat}](${row.runPath}) · ${control} | ${pass(row.passed)} | ${cut(row.full)} | ${deltas(row.full)} | ${cut(row.control)} | ${deltas(row.control)} | ${decimal(row.controlHostMax)} %${row.controlHostMax > 15 ? " (>15 %)" : ""} |`);
  }

  lines.push("", "## C, D und E · Freigabe und Physik", "",
    "C vergleicht das größte beobachtete Alter wartender und bereits freigegebener Teile sowie laufender und abgeschlossener Pläne mit 300 Schritten. Am Ende des Kugelfalls dürfen höchstens 200 Teile warten. Die Zahl ihrer Geländezellen und das Endalter werden getrennt ausgewiesen.",
    "Für D zählt der erste gemessene Bewegungsschritt. E nennt den ersten Rapier-Aufruf ab der ersten Körperfreigabe. Die Spalte enthält die direkte Rapier-Zeit und die Dauer einschließlich Physik-Wrapper.",
    "",
    "| Fall und Lauf | C | Peak exakt gezählter Teile / Ende | Peak gemeldeter Gelände-Zellen / Ende | Schritte mit unvollständiger Zählung | Höchstalter abgetrennt / freigegeben / Plan / Körperaufprall | Endalter abgetrennt / Plan / Körperaufprall | D / Bewegung | E / Freigabe → Physik / Rapier / Wrapper (ms) |",
    "|---|---|---|---|---:|---|---|---|---|");
  for (const run of runList.filter(run => required.includes(run.fixture) && run.lane === "simd-6t")) {
    const { gateMeasures: gates, waitHistory: wait, physicsAfterRelease: physics } = run;
    if (!wait) continue;
    const age = [wait.maxDetachedAge, wait.maxPublishedAge, wait.maxPlanAge, wait.maxBodyImpactAge].map(value => value ?? "–");
    const end = [wait.endDetachedAge, wait.endPlanAge, wait.endBodyImpactAge].map(value => value ?? "–");
    const endMarker = wait.endCountsExact === false ? " (unvollständig)" : "";
    lines.push(`| [${run.fixture} ${run.repeat}](${run.path}) | ${pass(gates?.c)} | ${wait.peakDetachedParts} / ${wait.endDetachedParts ?? "–"}${endMarker} | ${wait.peakDetachedCells} / ${wait.endDetachedCells ?? "–"}${endMarker} | ${wait.countInexactSteps} | ${age.join(" / ")} | ${end.join(" / ")} | ${pass(gates?.d)} / ${run.firstMovement ?? "–"} | ${pass(gates?.e)} / ${physics ? `${physics.releasedAt} → ${physics.physicsAt} / ${decimal(physics.physicsMs)} / ${decimal(physics.physicsStepMs)}` : "–"} |`);
  }
  const correctedCount = sum(runList.map(run =>
    (run.waitHistory?.capturedErrors?.length ?? 0) - (run.waitHistory?.errors?.length ?? 0)));
  if (correctedCount > 0) {
    lines.push("", `Die Aufnahme beanstandete ${correctedCount} weitere Schritte, in denen eine unvollständige Zählung gemeldet wurde. Die Rohdaten wurden mit der Bestandsregel für exakte Zählungen erneut ausgewertet. Das ursprüngliche Aufnahmeurteil bleibt im Einzelergebnis und Konsolenprotokoll erhalten.`);
  }

}
if ((followup && !pilot && !simdOnly) || clockProbe) {
  lines.push("", "## G7 · Serielle Vergleichsläufe und Haufen-Uhrläufe", "",
    "Der rechnerische Faktor ist min(1, 1000 ms / größte 60er-Summe Kernzeit). Er schätzt die Zeitdehnung allein aus der Kernzeit der gemessenen Schritte.",
    "Die seriellen Fälle und Haufen 800 verwenden die tatsächliche 60-Hz-Produkt-Uhr. Die gemessene Zeitdehnung beruht auf vollen einsekündigen Worker-Fenstern.",
    "",
    "| Fall und Lauf | Langschritte | Rechnerischer Faktor | Produkt-Uhr min. / Mittel / volle Sekunden unter 60 Schritten | Fremdlastmax. |",
    "|---|---:|---:|---|---|");
  for (const run of runList.filter(run => run.fixture === "haufen800" ||
    (required.includes(run.fixture) && run.lane.endsWith("0t")))) {
    const live = run.liveTimeScale;
    lines.push(`| [${run.fixture} ${run.lane}-${run.repeat}](${run.path}) | ${run.longSteps.length} | ${decimal(run.theoreticalTimeFactor)} | ${live ? `${decimal(live.minimum)} / ${decimal(live.average)} / ${live.belowSixtySeconds} von ${live.samples}` : "–"} | ${decimal(run.hostMaxBackgroundPercent)} %${run.hostLoadOver15 ? " (>15 %)" : ""} |`);
  }
  lines.push("", "### Laufende F4-Uhr bis zum Ruhekriterium", "",
    "Der feste Vergleichshash liegt bei Schritt 900. Danach wird bei einer 30er-Grenze ohne wache Körper und ohne Freigabewarteschlange oder bei Erreichen von Schritt 3.600 ein zweiter Hash angefordert. Das tatsächliche Antwortfenster des Workers kann zwischen Wiederholungen um Schritte variieren. Der feste Hash bleibt vergleichbar.",
    "",
    "| Bauart und Wiederholung | Ruhe-Grenze / erreicht | Hash angefordert nach | Tatsächlich gehashter Endschritt | Zusatzschritte | Zusätzliche Wandzeit (ms) |",
    "|---|---|---:|---:|---:|---:|");
  for (const run of runList.filter(run => run.liveF4Extension)) {
    const extension = run.liveF4Extension;
    lines.push(`| [${run.lane}-${run.repeat}](${run.path}) | ${extension.quietCheckpoint} / ${extension.reachedQuiet ? "ja" : "nein"} | ${extension.requestSentAfter} | ${extension.capturedHashStep} | ${extension.furtherSteps} | ${decimal(extension.additionalWallMs)} |`);
  }
}

if (Object.keys(workByLane).length) {
  lines.push("", "## A · Kalibrierung je Arbeitsart", "",
    "Die gemessene Gesamtzeit enthält auch Aufrufe ohne Einheiten. Die Rate teilt die gebuchten Einheiten durch die Zeit der Schritte mit Einheiten. Nullzeit trotz Einheiten kann durch die Taktauflösung entstehen.",
    "Fenster beginnen je Szene und Arbeitsart neu, enthalten mindestens 1.000 gebuchte Einheiten und schließen gemessene Zeit ohne Einheiten zwischen den Buchungen ein. Der kurze Rest am Ende einer Szene bleibt getrennt. Das JSON enthält die einzelnen Fenster und die P50-/P99-Werte der geladenen Rohdaten.",
    "",
    "| Bauart | Arbeitsart | Einheiten | Schritte mit Einheiten | Davon mit 0 ms | Zeit aller Schritte (ms) | Zeit der Schritte mit Einheiten (ms) | Einheiten je ms |",
    "|---|---|---:|---:|---:|---:|---:|---:|");
  for (const [lane, kinds] of Object.entries(workByLane)) {
    for (const [kind, v] of Object.entries(kinds)) {
      lines.push(`| ${lane} | ${kind} | ${v.units} | ${v.chargedSteps} | ${v.zeroTimedChargedSteps} | ${decimal(v.ms)} | ${decimal(v.chargedMs)} | ${decimal(v.chargedMs > 0 ? v.units / v.chargedMs : null)} |`);
    }
  }
  lines.push("", "Das A-Messziel für SIMD6 liegt bei 0,6–1,2 ms im P50 und höchstens 2 ms im P99 je 1.000 Einheiten.",
    "", "| Bauart | Arbeitsart | Abgeschlossene Fenster | P50 / P99 (ms je 1.000) | A-Messziel | Einheiten im kurzen Rest | Zeit im kurzen Rest (ms) |",
    "|---|---|---:|---|---|---:|---:|");
  for (const [lane, kinds] of Object.entries(workByLane)) {
    for (const [kind, v] of Object.entries(kinds)) {
      lines.push(`| ${lane} | ${kind} | ${v.windows} | ${decimal(v.windowMsPer1000Units?.p50)} / ${decimal(v.windowMsPer1000Units?.p99)} | ${pass(v.aWindowGoal)} | ${v.excludedTailUnits} | ${decimal(v.excludedTailMs)} |`);
    }
  }
}

lines.push("", "## Langschritte über 16,7 ms", "",
  "| Fall und Lauf | Schritte | Längster Schritt in ms | Teilzeiten je Langschritt | Vollständige Schrittfolge |",
  "|---|---:|---:|---|---|");
for (const run of runList.filter(run => run.longSteps.length)) {
  lines.push(`| ${run.fixture} ${run.lane}-${run.repeat} | ${run.longSteps.length} | ${decimal(max(run.longSteps.map(step => step.totalMs)))} | [JSON](${run.path}) | [Gzip](${run.raw}) |`);
}

lines.push("", "### Größte ausgewiesene Teilzeit je Langschritt", "",
  "Die Zuordnung vergleicht die gemessenen Hauptphasen. Die Felder werden nicht addiert. Die größte ausgewiesene Teilzeit allein belegt keine Ursache für die Überschreitung.",
  "",
  "| Phase | Langschritte | Längster zugeordneter Kernschritt (ms) | Max. Phase (ms) |",
  "|---|---:|---:|---:|");
for (const phase of overrunPhases) {
  lines.push(`| ${phase.phase} | ${phase.steps} | ${decimal(phase.coreMaxMs)} | ${decimal(phase.namedPhaseMaxMs)} |`);
}

lines.push("", "### Phasenmaxima außerhalb der Physik", "",
  "Die Maxima beziehen sich auf alle erfassten Schritte. Ein Teilwert kann in einer anderen ausgewiesenen Phase enthalten sein.",
  "",
  "| Phase | Maximum (ms) | Lauf |", "|---|---:|---|");
for (const peak of nonPhysicsPeaks) {
  lines.push(`| ${peak.phase} | ${decimal(peak.ms)} | [${peak.fixture} ${peak.lane}-${peak.repeat}](${peak.path}) |`);
}

if (returnColliderTotals) {
  lines.push("", "## Arbeitseinheiten für Rückführungskollider", "",
    `Geprüft wurden ${returnColliderTotals.steps} Schritte in ${returnColliderTotals.runs} Läufen. ${returnColliderTotals.violations} Schritte verletzten die Regel \`Nominalpreis × volle Operationen ≤ Collider-Einheiten ≤ Rückführungseinheiten ≤ gesamte Arbeitseinheiten\`. Gemessene Builds verwendeten folgende Nominalpreise je voller Operation: ${returnColliderTotals.fullColliderPrices.join(", ")}. Die Zähler umfassen Blockformen und Nähte.`,
    "",
    "| Fall | Geprüfte Schritte | Schritte mit Colliderarbeit | Operationen gesamt | Davon volle Operationen | Collider-Einheiten | Rückführungseinheiten | Alle Einheiten |",
    "|---|---:|---:|---:|---:|---:|---:|---:|");
  for (const fixture of fixtureNames) {
    const counters = colliderRuns.filter(run => run.fixture === fixture).map(run => run.returnCollider);
    if (!counters.length) continue;
    const values = ["steps", "activeSteps", "operations", "fullOperations", "colliderUnits", "returnUnits", "workUnits"]
      .map(field => sum(counters.map(counts => counts[field])));
    lines.push(`| ${fixture} | ${values.join(" | ")} |`);
  }
}

if (nonRapierResiduals.length) {
  lines.push("", "## Zeitrest nach Abzug der Rapier-Zeit", "",
    "Der Rest ist totalMs minus physicsMs. Er umfasst auch Mess- und JavaScript-Unterbrechungen. Die Spalte mit der größten gemessenen Teilphase ordnet den gesamten Rest keiner einzelnen Ursache zu.",
    "",
    "| Umfang | Schritte | Rest über 16,7 ms | Max. Rest (ms) | Gesamtschritt (ms) | Rapier (ms) | Größte gemessene Teilphase außerhalb Rapier | Lauf und Schritt |",
    "|---|---:|---:|---:|---:|---:|---|---|");
  for (const { cases, steps, overruns, peak } of nonRapierResiduals) {
    lines.push(`| ${cases} | ${steps} | ${overruns} | ${decimal(peak.residualMs)} | ${decimal(peak.totalMs)} | ${decimal(peak.physicsMs)} | ${peak.phase ?? "–"} (${decimal(peak.phaseMs)} ms) | [${peak.fixture} ${peak.lane}-${peak.repeat}](${peak.path}), Schritt ${peak.step} |`);
  }
  if (followup) {
    lines.push("", "### G2-Einzelschritte über 8 ms Restzeit", "",
      "| SIMD6-Pflichtlauf | Schritt | Rest (ms) | Gesamtschritt (ms) | Rapier (ms) | Größte gemessene Teilphase | Gebuchte Einheiten / verfügbar | Drei längste Arbeitsarten (ms / Einheiten) |",
      "|---|---:|---:|---:|---:|---|---|---|");
    for (const run of runList.filter(run => required.includes(run.fixture) && run.lane === "simd-6t")) {
      for (const step of run.nonRapierResidual?.g2Overruns ?? []) {
        const kinds = step.topKinds.map(kind => `${kind.kind} ${decimal(kind.ms)} / ${kind.units}`).join(", ");
        lines.push(`| [${run.fixture} ${run.repeat}](${run.path}) | ${step.step} | ${decimal(step.residualMs)} | ${decimal(step.totalMs)} | ${decimal(step.physicsMs)} | ${step.phase ?? "–"} ${decimal(step.phaseMs)} | ${step.workUnits} / ${step.workAvailableUnits} | ${kinds} |`);
      }
    }
  }
}

lines.push("", "## Bewegung und Partikelfraktion bei gleichem SIMD6-Modus", "",
  "| Fall und Lauf | Erste Bewegung vorher → nachher | Verschiebung ab Eingabe | Fester Schritt vorher → nachher | Fraktion beim festen Schritt vorher → nachher | Endschritt vorher → nachher | Fraktion am Ende vorher → nachher | Partikelbestand am Ende / Startzellen vorher → nachher |",
  "|---|---|---:|---|---|---|---|---|");
for (const row of comparisons) {
  const { fixed, end } = row;
  const before = relative(folder, join(baseFolder, row.fixture, "simd-6t-1.json")).replaceAll("\\", "/");
  const after = `${row.fixture}/simd-6t-${row.repeat}.json`;
  lines.push(`| [${row.fixture} Basis](${before}) → [Lauf ${row.repeat}](${after}) | ${row.firstMovementBase ?? "–"} → ${row.firstMovementCandidate ?? "–"} | ${row.firstMovementShift ?? "–"} | ${fixed.baselineStep} → ${fixed.candidateStep ?? "–"} | ${percent(fixed.baseline.fragmentShare)} → ${percent(fixed.candidate.fragmentShare)} | ${end.baselineStep} → ${end.candidateStep ?? "–"} | ${percent(end.baseline.fragmentShare)} → ${percent(end.candidate.fragmentShare)} | ${percent(end.baseline.presentParticleShare)} → ${percent(end.candidate.presentParticleShare)} |`);
}

const effectRuns = runList.filter(run => run.effectSteps && (run.fixture === "sphere-burst" ||
  (run.lane === "simd-6t" && ["F4", "hall-roof", "hall-spheres", "hall-roof-cuts"].includes(run.fixture))));
if (effectRuns.length) {
  lines.push("", "## Beginn und Abarbeitung der Wirkung", "",
    "| Fall und Lauf | Eingabeschritt | Erste gemeldete Zellabnahme | Erste Körperfreigabe | Erste Bewegung | Zuerst leer nach Stoß | Ältestes Edit-Angebot (Schritte) |",
    "|---|---:|---:|---:|---:|---:|---:|");
  for (const run of effectRuns) {
    const { input, firstRemoval, firstRelease, firstBurstDrain } = run.effectSteps;
    lines.push(`| [${run.fixture} ${run.lane}-${run.repeat}](${run.path}) | ${input} | ${firstRemoval ?? "–"} | ${firstRelease ?? "–"} | ${run.firstMovement ?? "–"} | ${firstBurstDrain ?? "–"} | ${run.editAdmission?.oldestWaitSteps ?? "–"} |`);
  }
}
if (missing.length) {
  lines.push("", "## Fehlende Läufe", "");
  for (const fixture of fixtureNames) {
    const absent = missing.filter(run => run.fixture === fixture);
    if (absent.length) lines.push(`- ${fixture}: ${absent.map(run => `${run.lane}-${run.repeat}`).join(", ")}`);
  }
}
console.log(lines.join("\n"));
