const massToleranceKg = 0.000001;
const stockFields = {
  initial: ["initialCells", "initialMassKg"],
  fixed: ["terrainCells", "terrainMassKg"],
  loose: ["looseCells", "looseMassKg"],
  bodies: ["bodyCells", "bodyMassKg"],
  flight: ["particleCells", "particleMassKg"],
  directRemoved: ["directRemovedCellsTotal", "directRemovedMassKg"],
  unspawned: ["unspawnedCells", "unspawnedMassKg"],
  implicitLost: ["implicitLostCellsTotal", "implicitLostMassKg"],
};
const stocks = Object.keys(stockFields);
const equalsMass = (a, b) => Number.isFinite(a) && Number.isFinite(b) && Math.abs(a - b) <= massToleranceKg;
const count = n => Number.isSafeInteger(n) && n >= 0;

export function auditMaterials(report, initial, previous) {
  const rows = report.materialBalance;
  if (!Array.isArray(rows) || rows.length !== 15) return ["expected 15 material balances"];
  const errors = [];
  const totals = Object.fromEntries(stocks.map(name => [name, { cells: 0, massKg: 0 }]));
  for (const [id, row] of rows.entries()) {
    if (row?.materialId !== id || stocks.some(name =>
      !count(row[name]?.cells) || !Number.isFinite(row[name]?.massKg) || row[name].massKg < 0)) {
      errors.push(`invalid material balance for id ${id}`);
      continue;
    }
    let cells = 0, massKg = 0;
    for (const name of stocks) {
      totals[name].cells += row[name].cells;
      totals[name].massKg += row[name].massKg;
      if (name !== "initial") {
        cells += row[name].cells;
        massKg += row[name].massKg;
      }
    }
    if (cells !== row.initial.cells || !equalsMass(massKg, row.initial.massKg)) {
      errors.push(`material ${id}: accounted ${cells}/${massKg}, initial ${row.initial.cells}/${row.initial.massKg}`);
    }
    if (initial && (row.initial.cells !== initial[id]?.initial.cells ||
      !equalsMass(row.initial.massKg, initial[id]?.initial.massKg))) {
      errors.push(`initial balance changed for material ${id}`);
    }
    if (Array.isArray(report.implicitLosses)) {
      let lostCells = previous?.[id]?.implicitLost.cells ?? 0;
      let lostMass = previous?.[id]?.implicitLost.massKg ?? 0;
      for (const event of report.implicitLosses) {
        if (event.materialId !== id) continue;
        lostCells += event.cellCount;
        lostMass += event.massKg;
      }
      if (lostCells !== row.implicitLost.cells || !equalsMass(lostMass, row.implicitLost.massKg)) {
        errors.push(`loss events do not match material ${id}`);
      }
    }
  }
  for (const [name, [cellsField, massField]] of Object.entries(stockFields)) {
    const stock = totals[name];
    if (stock.cells !== report[cellsField] || !equalsMass(stock.massKg, report[massField])) {
      errors.push(`aggregate ${name}: materials ${stock.cells}/${stock.massKg}, report ${report[cellsField]}/${report[massField]}`);
    }
  }
  return errors;
}

export function auditSchuttStep(row, allowBelowFloor = false) {
  const fields = ["looseCells", "looseActiveCells", "flightPackets", "particleCells",
    "depositedCellsTotal", "looseWorkUnits", "oldestPacketWaitSteps"];
  const errors = fields.filter(field => !count(row[field])).map(field => `invalid ${field}`);
  if (!count(row.workUnits) || !count(row.workAvailableUnits) ||
      row.workUnits > Math.min(6000, row.workAvailableUnits)) {
    errors.push("world exceeded its available work budget");
  }
  const loose = row.workByKind?.loose;
  if (row.looseWorkUnits > row.workUnits ||
      row.looseWorkUnits !== loose?.units || !Number.isFinite(loose?.ms) || loose.ms < 0) {
    errors.push("invalid loose stock/work accounting");
  }
  if ((row.flightPackets === 0) !== (row.particleCells === 0) ||
      row.flightPackets > row.particleCells || row.particleCells > row.flightPackets * 64) {
    errors.push("invalid flight packet bounds");
  }
  if (!Array.isArray(row.implicitLosses)) {
    errors.push("missing implicit loss records");
  } else {
    for (const loss of row.implicitLosses) {
      if (loss.reason !== "outsideWorldSide" && !(allowBelowFloor && loss.reason === "belowFloor")) {
        errors.push(`unexpected loss: ${loss.reason} (${loss.cellCount} cells)`);
      }
    }
  }
  return errors;
}

export const quietFields = ["particleCells", "flightPackets", "looseActiveCells", "activeBodies", "releaseQueueLength",
  "pendingImpactCells", "impactPending", "detachedWaitingCells", "generationPending", "connectivityPending",
  "fracturePlansPending", "editsWaiting", "editsInProgress", "returnWorkUnits", "returnCommitDemandUnits",
  "returnBudgetBlockedBodies"];

export function isSchuttQuiet(report) {
  return report.looseHistoryPending !== true && quietFields.every(field => report[field] === 0);
}

const workCounters = ["depositSearchesStarted", "depositSearchesDiscarded", "depositDiscardedWorkUnits",
  "retirementPreparationsStarted", "retirementPreparationsDiscarded", "retirementDiscardedWorkUnits",
  "looseColliderTileChanges", "looseSleepingBodiesWoken", "looseAwakeSleepTimersReset"];
const discardReasons = ["terrain", "rubble", "landingSurface", "neighborMovedOrWoken", "other"];

export class WorkAudit {
  sums = Object.fromEntries(workCounters.map(field => [field, 0]));
  reasons = Object.fromEntries(discardReasons.map(reason => [reason, 0]));
  losses = { outsideWorldSide: 0, belowFloor: 0 };
  work = 0;
  sleepAge = 0;
  complete = true;

  add(row) {
    const reasons = row.retirementDiscardsByReason;
    if (!count(row.workUnits) || !count(row.maxSleepingBodyAgeSteps) || workCounters.some(key => !count(row[key]))
      || !Array.isArray(row.implicitLosses) || row.implicitLosses.some(loss =>
        !Object.hasOwn(this.losses, loss.reason) || !count(loss.cellCount) || loss.cellCount === 0)
      || !reasons || discardReasons.some(reason => !count(reasons[reason]))
      || discardReasons.reduce((sum, reason) => sum + reasons[reason], 0) !== row.retirementPreparationsDiscarded) {
      this.complete = false;
      return;
    }
    this.work += row.workUnits;
    this.sleepAge = Math.max(this.sleepAge, row.maxSleepingBodyAgeSteps);
    for (const key of workCounters) this.sums[key] += row[key];
    for (const reason of discardReasons) this.reasons[reason] += reasons[reason];
    for (const loss of row.implicitLosses) this.losses[loss.reason] += loss.cellCount;
  }

  result() {
    if (!this.complete) return null;
    const discarded = this.sums.depositDiscardedWorkUnits + this.sums.retirementDiscardedWorkUnits;
    return { ...this.sums, retirementDiscardsByReason: this.reasons, lostCellsByReason: this.losses,
      work: this.work, discarded, sleepAge: this.sleepAge,
      discardedShare: this.work ? discarded / this.work : 0 };
  }
}

export function auditProgress(rows) {
  const phaseNames = ["scheduling", "loose", "edits", "escaped", "impact", "retirement", "damage",
    "release", "physics", "restAndReport", "displayChanges"];
  const workAudit = new WorkAudit();
  const residuals = [];
  let emergencyCells = 0;
  for (const row of rows) {
    if (!Number.isFinite(row.totalMs) || row.totalMs < 0 ||
        phaseNames.some(key => !Number.isFinite(row.phaseTimings?.[key]) || row.phaseTimings[key] < 0) ||
        !Array.isArray(row.emergencyDeposits)) return null;
    for (const event of row.emergencyDeposits) {
      if (!Array.isArray(event.cell) || event.cell.length !== 3 || !event.cell.every(Number.isSafeInteger) ||
          !count(event.materialId) || event.materialId >= 15 || !count(event.cellCount) || event.cellCount === 0) return null;
      emergencyCells += event.cellCount;
    }
    workAudit.add(row);
    const accounted = phaseNames.reduce((sum, key) => sum + row.phaseTimings[key], 0);
    residuals.push(Math.abs(row.totalMs - accounted));
  }
  const progress = workAudit.result();
  if (!residuals.length || !progress) return null;
  residuals.sort((a, b) => a - b);
  return { ...progress, emergencyCells,
    residualP999Ms: residuals[Math.ceil(residuals.length * .999) - 1], residualMaxMs: residuals.at(-1) };
}

export function timingSummary(rows, frames) {
  const own = rows.map(row => row.totalMs - row.physicsMs);
  const valid = values => values.length > 0 && values.every(value => Number.isFinite(value) && value >= 0);
  const intervals = frames.map(frame => frame.cpuIntervalMs).filter(value => value !== null);
  const projection = rows.filter(row => Number.isFinite(row.displayProjectionMs) && row.displayProjectionMs >= 0)
    .map(row => ({
      step: row.step,
      coreMs: row.totalMs,
      projectionMs: row.displayProjectionMs,
      coreAndProjectionMs: row.totalMs + row.displayProjectionMs,
    }));
  const activeLoose = rows.map(row => row.workByKind?.loose)
    .filter(sample => sample && sample.units > 0 && Number.isFinite(sample.ms));
  const looseRates = activeLoose.map(sample => 1000 * sample.ms / sample.units);
  const percentile = (values, p) => {
    if (!valid(values)) return null;
    return [...values].sort((a, b) => a - b)[Math.ceil(values.length * p) - 1];
  };
  let worst = null;
  if (rows.length >= 60 && valid(rows.map(row => row.totalMs))) {
    let total = 0;
    for (const [i, row] of rows.entries()) {
      total += row.totalMs;
      if (i >= 60) total -= rows[i - 60].totalMs;
      if (i >= 59 && (worst === null || total > worst.totalMs)) {
        worst = { totalMs: total, firstStep: rows[i - 59].step, lastStep: row.step };
      }
    }
  }
  return {
    looseCalibration: {
      activeSteps: activeLoose.length,
      units: activeLoose.reduce((sum, sample) => sum + sample.units, 0),
      ms: activeLoose.reduce((sum, sample) => sum + sample.ms, 0),
      medianMsPer1000: percentile(looseRates, .5),
      p99MsPer1000: percentile(looseRates, .99),
    },
    totalMaxMs: percentile(rows.map(row => row.totalMs), 1),
    ownP999Ms: percentile(own, 0.999),
    ownMaxMs: percentile(own, 1),
    worstSecondMeanMs: worst === null ? null : worst.totalMs / 60,
    worstSecond: worst,
    frameSamples: intervals.length,
    frameP95Ms: percentile(intervals, 0.95),
    frameMaxMs: percentile(intervals, 1),
    projectionSamples: projection.length,
    largestProjections: [...projection].sort((a, b) => b.projectionMs - a.projectionMs).slice(0, 3),
    largestCoreAndProjection: [...projection].sort((a, b) => b.coreAndProjectionMs - a.coreAndProjectionMs).slice(0, 3),
  };
}

export function stockSummary(row) {
  return Object.fromEntries(Object.entries(stockFields).map(([name, [cellsField, massField]]) =>
    [name, { cells: row[cellsField], massKg: row[massField] }]));
}
