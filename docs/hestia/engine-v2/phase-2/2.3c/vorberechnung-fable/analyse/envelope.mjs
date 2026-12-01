// Läufe mit identischem Simulationsverlauf schrittweise vergleichen. Das Minimum
// über die Läufe schätzt die Rechenzeit ohne Störung durch den Rechner.
import { readdirSync, statSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { loadSteps, split, kernelMs, PHASES } from './phases.mjs';

const root = process.argv[2];
const filter = process.argv[3];
const align = process.argv[4] === 'edit';

function find(dir, out = []) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) find(path, out);
    else if (name === 'browser.json' || /-r\d\.json$/.test(name)) out.push(path);
  }
  return out;
}

const runs = [];
for (const file of find(root).sort()) {
  const parts = relative(root, file).split(sep);
  const name = parts.length > 2 ? `${parts[0]}/${parts[1]}` : parts.join('/');
  if (!name.includes(filter)) continue;
  const { steps } = loadSteps(file);
  const edit = align ? steps.findIndex(({ report }) => report.removedCells > 0) : 0;
  runs.push({ name, steps: steps.slice(Math.max(0, edit)) });
}
const length = Math.min(...runs.map((run) => run.steps.length));
const state = (r) => `${r.bodyCount},${r.activeBodies},${r.movingBodies},${r.workUnits},${r.terrainCells}`;
let identical = 0;
for (let i = 0; i < length; i++) {
  const first = state(runs[0].steps[i].report);
  if (runs.every((run) => state(run.steps[i].report) === first)) identical += 1;
}
console.log(`${runs.length} Läufe, ${length} gemeinsame Schritte, davon ${identical} mit identischem Zustand`);

for (const limit of [16.7, 25]) {
  let minOver = 0;
  let medianOver = 0;
  let maxOver = 0;
  const sums = Object.fromEntries(PHASES.map((phase) => [phase, 0]));
  let total = 0;
  let stillOverWithoutKernel = 0;
  let workFree = 0;
  for (let i = 0; i < length; i++) {
    const sorted = runs.map((run) => run.steps[i].report).sort((a, b) => a.totalMs - b.totalMs);
    const fastest = sorted[0];
    const median = sorted[Math.floor((sorted.length - 1) / 2)];
    maxOver += sorted[sorted.length - 1].totalMs > limit;
    medianOver += median.totalMs > limit;
    if (fastest.totalMs <= limit) continue;
    minOver += 1;
    const parts = split(fastest);
    for (const phase of PHASES) sums[phase] += parts[phase];
    total += fastest.totalMs;
    stillOverWithoutKernel += fastest.totalMs - kernelMs(parts) > limit;
    workFree += fastest.workUnits === 0;
  }
  console.log(`\nGrenze ${limit} ms: in mindestens einem Lauf darüber ${maxOver}, im mittleren Lauf ${medianOver}, in jedem Lauf (auch im schnellsten) ${minOver}`);
  if (minOver > 0) {
    const shares = PHASES.filter((phase) => sums[phase] > 0.005 * total)
      .sort((a, b) => sums[b] - sums[a])
      .map((phase) => `${phase} ${(100 * sums[phase] / total).toFixed(1)}%`).join(', ');
    console.log(`  Anteile im schnellsten Lauf dieser Schritte: ${shares}`);
    console.log(`  davon ohne jede Kernarbeit weiter über der Grenze: ${stillOverWithoutKernel}; Schritte ganz ohne Arbeitseinheiten: ${workFree}`);
  }
}

// Schlechteste Sekunde (60 Schritte) auf Basis des schnellsten Laufs je Schritt.
const fastestTotals = [];
const fastestPhysics = [];
for (let i = 0; i < length; i++) {
  const reports = runs.map((run) => run.steps[i].report);
  fastestTotals.push(Math.min(...reports.map((r) => r.totalMs)));
  fastestPhysics.push(Math.min(...reports.map((r) => r.physicsMs)));
}
let worst = 0;
let worstAt = 0;
let window = 0;
for (let i = 0; i < length; i++) {
  window += fastestTotals[i];
  if (i >= 60) window -= fastestTotals[i - 60];
  if (i >= 59 && window > worst) {
    worst = window;
    worstAt = i - 59;
  }
}
const sum = (list) => list.reduce((a, b) => a + b, 0);
console.log(`\nSchnellster Lauf je Schritt: Summe ${sum(fastestTotals).toFixed(0)} ms, davon Physik ${sum(fastestPhysics).toFixed(0)} ms; schlechteste 60 Schritte im Mittel ${(worst / 60).toFixed(1)} ms ab Schritt ${runs[0].steps[worstAt].report.step}`);
for (const run of runs) {
  const totals = run.steps.slice(0, length).map(({ report }) => report.totalMs);
  console.log(`  ${run.name}: Summe ${sum(totals).toFixed(0)} ms, Faktor zum schnellsten ${(sum(totals) / sum(fastestTotals)).toFixed(2)}`);
}
