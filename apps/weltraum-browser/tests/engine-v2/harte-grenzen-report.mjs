import { readFile, stat } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { gunzipSync } from "node:zlib";

const [output, format] = process.argv.slice(2);
if (!output || (format !== undefined && format !== "--json" && format !== "--csv")) {
  throw new Error("Usage: node harte-grenzen-report.mjs <candidate-evidence-directory> [--json|--csv]");
}
const folder = resolve(output);
const baseFolder = join(dirname(folder), "base-rx");
const required = ["F1", "F2", "F3", "F4", "F5", "F6", "hall-spheres", "hall-roof-cuts", "sphere-burst", "haufen800"];
const timings = ["F4", "hall-spheres", "hall-roof-cuts"];
const lanes = ["scalar-0t", "simd-0t", "scalar-6t", "simd-6t"];
const repeats = [1, 2, 3];
const read = file => readFile(file, "utf8").catch(error => {
  if (error.code !== "ENOENT") throw error;
});
const json = async file => {
  const contents = await read(file);
  return contents === undefined ? undefined : JSON.parse(contents);
};
const host = ((await read(join(folder, "host.jsonl"))) ?? "").split(/\r?\n/).filter(Boolean).map(line => JSON.parse(line));
const max = values => values.length ? Math.max(...values) : null;
const sum = values => values.reduce((total, value) => total + value, 0);
const comparison = (run, baseline) => baseline === null || run === null ? null : run - baseline;
const fullColliderUnits = 650;
const inclusiveTimers = new Set(["totalMs", "physicsMs", "physicsStepMs", "physicsReserveMs"]);
async function stepMeasurements(raw, expectedStepCount) {
  const { steps } = JSON.parse(gunzipSync(await readFile(join(folder, raw))));
  if (steps.length !== expectedStepCount) throw new Error(`${raw}: collider billing step count mismatch`);
  const totals = { steps: steps.length, activeSteps: 0, colliderUnits: 0, returnUnits: 0, workUnits: 0,
    operations: 0, fullOperations: 0, maxColliderUnits: 0, firstFull: null, firstFullAt3000: null, violations: [] };
  const nonRapierResidual = { peak: null, overruns: [] };
  for (const [index, { report }] of steps.entries()) {
    const { step, workAvailableUnits, workUnits, returnWorkUnits, returnColliderWorkUnits: colliderUnits,
      returnColliderOperations: operations, returnColliderFullOperations: fullOperations } = report;
    const residualMs = report.totalMs - report.physicsMs;
    if (!Number.isFinite(residualMs)) throw new Error(`${raw}: invalid residual at step ${step}`);
    const setsPeak = !nonRapierResidual.peak || residualMs > nonRapierResidual.peak.residualMs;
    if (setsPeak || residualMs > 16.7) {
      const [phase, phaseMs] = Object.entries(report)
        .filter(([name, ms]) => name.endsWith("Ms") && !inclusiveTimers.has(name) && Number.isFinite(ms))
        .sort((a, b) => b[1] - a[1])[0] ?? [null, null];
      const measurement = { step, residualMs, totalMs: report.totalMs, physicsMs: report.physicsMs, phase, phaseMs };
      if (setsPeak) nonRapierResidual.peak = measurement;
      if (residualMs > 16.7) nonRapierResidual.overruns.push(measurement);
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
  }
  return { returnCollider: totals, nonRapierResidual };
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

for (const fixture of [...required, "hall-roof"]) {
  for (const lane of lanes) {
    for (const repeat of repeats) {
      const path = `${fixture}/${lane}-${repeat}.json`;
      const raw = `${fixture}/${lane}-${repeat}.steps.json.gz`;
      const report = await json(join(folder, path));
      if (!report) {
        if (required.includes(fixture)) missing.push({ fixture, lane, repeat });
        continue;
      }
      if (report.fixture !== fixture || report.lane !== lane || report.repeat !== repeat) {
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
      const { returnCollider, nonRapierResidual } = format !== "--csv" && Array.isArray(report.colliderUnitViolations)
        ? await stepMeasurements(raw, stepCount) : {};
      if (returnCollider && JSON.stringify(returnCollider.violations) !== JSON.stringify(report.colliderUnitViolations)) {
        throw new Error(`${path}: step and run collider billing checks disagree`);
      }
      if (format === "--csv") {
        for (const { step, totalMs, phases } of report.longSteps) {
          longStepRows.push({ fixture, lane, repeat, step, totalMs, ...phases });
        }
      }
      runList.push({
        fixture, lane, repeat, path, raw, fixed, end, coreOk, wasmSha256: report.endReplay?.wasmSha256,
        chrome: report.chrome, gpuSamples: (report.timing?.gpuFrames ?? 0) - (report.timing?.missingGpuFrames ?? 0),
        timingError: report.timingError ?? null, phaseErrors: report.phaseErrors,
        stepCount, returnCollider, nonRapierResidual,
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
        firstMovementDelaySteps: report.firstMovementDelaySteps, particleFractionFixed: report.particleFractionFixed,
        particleFractionEnd: report.particleFractionEnd, g2: report.checks.worstAverageLe8,
        hostSamples: samples.length, hostMaxBackgroundPercent: max(foreign),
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
for (const fixture of [...required, "hall-roof"]) {
  for (const lane of lanes) {
    const runs = runList.filter(run => run.fixture === fixture && run.lane === lane);
    if (!runs.length) continue;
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
      g2: !timings.includes(fixture) || lane !== "simd-6t" ? null : runs.map(run => run.g2),
      workBudgetOk: runs.every(run => run.workBudgetOk),
      balanceOk: runs.every(run => run.cellAndMassBalanceOk),
      repeatableFixedAndEndHashes: runs.length < 2 ? null
        : new Set(runs.map(run => JSON.stringify([run.fixed, run.end]))).size === 1,
      hostMaxBackgroundPercent: max(runs.map(run => run.hostMaxBackgroundPercent).filter(Number.isFinite)),
      hostGaps: runs.filter(run => !run.hostSamples).map(run => run.repeat),
    });
  }
}

const comparisons = [];
for (const fixture of ["F4", "hall-spheres", "hall-roof"]) {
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

const result = {
  requiredRuns: required.length * lanes.length * repeats.length,
  completedRequiredRuns: runList.filter(run => required.includes(run.fixture)).length,
  missing, groups, runs: runList, comparisons,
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
  ...Object.fromEntries(["steps", "activeSteps", "colliderUnits", "returnUnits", "workUnits", "operations", "fullOperations"]
    .map(field => [field, sum(colliderRuns.map(run => run.returnCollider[field]))])),
  violations: sum(colliderRuns.map(run => run.returnCollider.violations.length)),
  maxColliderUnits: max(colliderRuns.map(run => run.returnCollider.maxColliderUnits)),
} : undefined;
const nonRapierResiduals = [{
  cases: "Pflichtläufe", runs: colliderRuns.filter(run => required.includes(run.fixture)),
}, {
  cases: "Zusätzliche Hallendachläufe", runs: colliderRuns.filter(run => run.fixture === "hall-roof"),
}].filter(group => group.runs.length).map(({ cases, runs }) => {
  const rows = runs.map(run => ({
    fixture: run.fixture, lane: run.lane, repeat: run.repeat, path: run.path, ...run.nonRapierResidual.peak,
  }));
  return {
    cases, steps: sum(runs.map(run => run.stepCount)),
    overruns: sum(runs.map(run => run.nonRapierResidual.overruns.length)),
    peak: rows.sort((a, b) => b.residualMs - a.residualMs)[0],
  };
});
if (format === "--json") {
  console.log(JSON.stringify({ ...result, overrunPhases, nonPhysicsPeaks, returnColliderTotals, nonRapierResiduals }, null, 2));
  process.exit(0);
}

const decimal = value => value === null || value === undefined ? "–" : value.toFixed(3);
const percent = value => value === null || value === undefined ? "–" : `${(100 * value).toFixed(4)} %`;
const pass = value => value === null || value === undefined ? "–" : value ? "PASS" : "FAIL";
const lines = [
  "# Auswertung der sichtbaren Chrome-Läufe",
  "",
  `${result.completedRequiredRuns}/${result.requiredRuns} Pflichtläufe mit Rohdaten. Ein zusätzlicher Hallendachlauf dient dem Bewegungsvergleich.`,
  "Ein Strich kennzeichnet einen fehlenden oder nicht einschlägigen Wert. Die Fremdlast ist der höchste überlappende Host-Messwert.",
  "",
  "| Fall | Bauart | Läufe | Schritte | Kern-Max. ms | Höchstes 60er-Mittel ms | >16,7 ms | G2 je Lauf | G3 / Max. Einheiten | G4 / Ereigniszellen | Fremdlast max. % | Hashwiederholung |",
  "|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|",
];
for (const group of groups) {
  const runs = runList.filter(run => run.fixture === group.fixture && run.lane === group.lane);
  const links = runs.map(run => `[${run.repeat}](${run.path})`).join(", ");
  const g2 = group.g2 ? group.g2.map(pass).join(", ") : "–";
  lines.push(`| ${group.fixture} | ${group.lane} | ${links} | ${group.checkedSteps} | ${decimal(group.maxMs)} | ${decimal(group.worstAverageMs)} | ${group.longSteps} | ${g2} | ${pass(group.workBudgetOk)} / ${group.maxWorkUnits ?? "–"} | ${pass(group.balanceOk)} / ${group.explicitLossEventCells} | ${decimal(group.hostMaxBackgroundPercent)} | ${pass(group.repeatableFixedAndEndHashes)} |`);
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
    `Geprüft wurden ${returnColliderTotals.steps} Schritte in ${returnColliderTotals.runs} Läufen. ${returnColliderTotals.violations} Schritte verletzten die Regel \`650 × volle Operationen ≤ Collider-Einheiten ≤ Rückführungseinheiten ≤ gesamte Arbeitseinheiten\`. Die Zähler umfassen Blockformen und Nähte.`,
    "",
    "| Fall | Geprüfte Schritte | Schritte mit Colliderarbeit | Operationen gesamt | Davon volle Operationen | Collider-Einheiten | Rückführungseinheiten | Alle Einheiten |",
    "|---|---:|---:|---:|---:|---:|---:|---:|");
  for (const fixture of [...required, "hall-roof"]) {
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
  lines.push("", "## Fehlende Pflichtläufe", "");
  for (const fixture of required) {
    const absent = missing.filter(run => run.fixture === fixture);
    if (absent.length) lines.push(`- ${fixture}: ${absent.map(run => `${run.lane}-${run.repeat}`).join(", ")}`);
  }
}
console.log(lines.join("\n"));
