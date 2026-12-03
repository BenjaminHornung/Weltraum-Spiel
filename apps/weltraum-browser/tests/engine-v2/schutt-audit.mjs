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

export function auditMaterials(report, initial) {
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
  }
  for (const [name, [cellsField, massField]] of Object.entries(stockFields)) {
    const stock = totals[name];
    if (stock.cells !== report[cellsField] || !equalsMass(stock.massKg, report[massField])) {
      errors.push(`aggregate ${name}: materials ${stock.cells}/${stock.massKg}, report ${report[cellsField]}/${report[massField]}`);
    }
  }
  return errors;
}

export function auditSchuttStep(row) {
  const fields = ["looseCells", "looseActiveCells", "flightPackets", "particleCells",
    "depositedCellsTotal", "looseWorkUnits", "oldestPacketWaitSteps"];
  const errors = fields.filter(field => !count(row[field])).map(field => `invalid ${field}`);
  const loose = row.workByKind?.loose;
  if (row.looseWorkUnits > row.workUnits ||
      row.looseWorkUnits !== loose?.units || !Number.isFinite(loose?.ms) || loose.ms < 0) {
    errors.push("invalid loose stock/work accounting");
  }
  if ((row.flightPackets === 0) !== (row.particleCells === 0) ||
      row.flightPackets > row.particleCells || row.particleCells > row.flightPackets * 64) {
    errors.push("invalid flight packet bounds");
  }
  if (!Array.isArray(row.implicitLosses) || row.implicitLosses.some(loss => loss.reason !== "belowFloor")) {
    errors.push("implicit loss other than belowFloor or missing loss records");
  }
  return errors;
}

export const quietFields = ["particleCells", "flightPackets", "looseActiveCells", "activeBodies", "releaseQueueLength",
  "pendingImpactCells", "impactPending", "detachedWaitingCells", "generationPending", "connectivityPending",
  "fracturePlansPending", "editsWaiting", "editsInProgress", "returnWorkUnits", "returnCommitDemandUnits",
  "returnBudgetBlockedBodies"];

export function isSchuttQuiet(report) {
  return quietFields.every(field => report[field] === 0);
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
