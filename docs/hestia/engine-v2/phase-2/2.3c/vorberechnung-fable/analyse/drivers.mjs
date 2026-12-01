// Wovon hängt die Physikzeit ab? Basis: schnellster Lauf je Schritt über
// Läufe mit identischem Verlauf (Störungen des Rechners herausgerechnet).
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
  runs.push(steps.slice(Math.max(0, edit)));
}
const length = Math.min(...runs.map((run) => run.length));
const fastest = [];
for (let i = 0; i < length; i++) {
  const reports = runs.map((run) => run[i].report);
  const best = reports.reduce((a, b) => (a.totalMs <= b.totalMs ? a : b));
  // Jede Phase einzeln mit ihrem Minimum, damit ein gestörter Abschnitt nicht zählt.
  const parts = reports.map(split);
  const minimum = Object.fromEntries(PHASES.map((phase) => [phase, Math.min(...parts.map((p) => p[phase]))]));
  fastest.push({ report: best, parts: minimum });
}
const sum = (list) => list.reduce((a, b) => a + b, 0);

// 1. Gesamtzeit je Phase.
const totals = Object.fromEntries(PHASES.map((phase) => [phase, sum(fastest.map((s) => s.parts[phase]))]));
const all = sum(Object.values(totals));
console.log(`Gesamtzeit ${all.toFixed(0)} ms über ${length} Schritte (Minimum je Phase und Schritt):`);
console.log('  ' + PHASES.filter((p) => totals[p] > 0.002 * all).sort((a, b) => totals[b] - totals[a])
  .map((p) => `${p} ${totals[p].toFixed(0)} ms (${(100 * totals[p] / all).toFixed(1)}%)`).join(', '));

// 2. Physikzeit nach Zahl wacher Körper.
console.log('\nPhysik je Schritt nach wachen Körpern (ein Teilschritt = Physik / Teilschritte):');
const bins = new Map();
for (const { report, parts } of fastest) {
  const bin = Math.min(240, Math.floor(report.activeBodies / 20) * 20);
  const entry = bins.get(bin) ?? { steps: 0, physics: 0, perSubstep: 0, max: 0, moving: 0, quiet: 0 };
  entry.steps += 1;
  entry.physics += parts.physics;
  entry.perSubstep += parts.physics / Math.max(1, report.physicsSubsteps);
  entry.max = Math.max(entry.max, parts.physics);
  entry.moving += report.movingBodies;
  entry.quiet += report.quietAwakeBodies ?? 0;
  bins.set(bin, entry);
}
for (const [bin, e] of [...bins].sort((a, b) => a[0] - b[0])) {
  console.log(`  wach ${String(bin).padStart(3)}–${String(bin + 19).padEnd(3)}: ${String(e.steps).padStart(5)} Schritte, Physik Mittel ${(e.physics / e.steps).toFixed(2)} ms, je Teilschritt ${(e.perSubstep / e.steps).toFixed(2)} ms, Maximum ${e.max.toFixed(1)} ms, davon bewegt im Mittel ${(e.moving / e.steps).toFixed(0)}, ruhig-wach ${(e.quiet / e.steps).toFixed(0)}`);
}

// 3. Wache, aber ruhige Körper: Zeit in Schritten, in denen kein Körper schnell ist.
let quietSteps = 0;
let quietPhysics = 0;
let mostlyQuietPhysics = 0;
for (const { report, parts } of fastest) {
  if (report.activeBodies > 0 && report.movingBodies === 0) {
    quietSteps += 1;
    quietPhysics += parts.physics;
  }
  if (report.activeBodies > 0) {
    mostlyQuietPhysics += parts.physics * ((report.quietAwakeBodies ?? 0) / report.activeBodies);
  }
}
console.log(`\nSchritte mit wachen, aber keinem bewegten Körper: ${quietSteps}, Physik darin ${quietPhysics.toFixed(0)} ms (${(100 * quietPhysics / totals.physics).toFixed(1)}% der Physik)`);
console.log(`Physik anteilig nach ruhig-wachen Körpern (Anteil ruhig-wach an wach je Schritt): ${mostlyQuietPhysics.toFixed(0)} ms (${(100 * mostlyQuietPhysics / totals.physics).toFixed(1)}%)`);

// 4. Teilschritte.
let substepExtra = 0;
let substepSteps = 0;
for (const { report, parts } of fastest) {
  if (report.physicsSubsteps > 1) {
    substepSteps += 1;
    substepExtra += parts.physics * (1 - 1 / report.physicsSubsteps);
  }
}
console.log(`Schritte mit mehr als einem Teilschritt: ${substepSteps}, Mehrzeit gegenüber einem Teilschritt ${substepExtra.toFixed(0)} ms (${(100 * substepExtra / totals.physics).toFixed(1)}% der Physik)`);

// 5. Einfügen neuer Körper: Physik im Einfügeschritt gegen den Schritt davor.
let insertSteps = 0;
let inserted = 0;
let delta = 0;
for (let i = 1; i < length; i++) {
  const now = fastest[i];
  const before = fastest[i - 1];
  if (now.report.newBodies > 0 && before.report.newBodies === 0) {
    insertSteps += 1;
    inserted += now.report.newBodies;
    delta += now.parts.physics / Math.max(1, now.report.physicsSubsteps)
      - before.parts.physics / Math.max(1, before.report.physicsSubsteps);
  }
}
console.log(`Einfügeschritte nach einem Schritt ohne Einfügen: ${insertSteps} mit ${inserted} Körpern, Physik-Mehrzeit je Teilschritt gegenüber dem Vorschritt im Mittel ${(delta / Math.max(1, insertSteps)).toFixed(2)} ms je Schritt, ${(delta / Math.max(1, inserted)).toFixed(2)} ms je Körper`);

// 6. Schritt nach einer Rückführung (Collider des Geländes ersetzt).
let returnSteps = 0;
let returnDelta = 0;
let wakeAfterReturn = 0;
for (let i = 1; i + 1 < length; i++) {
  const now = fastest[i];
  if (now.report.returnedBodies > 0) {
    returnSteps += 1;
    returnDelta += fastest[i + 1].parts.physics - fastest[i - 1].parts.physics;
    wakeAfterReturn += Math.max(0, fastest[i + 1].report.activeBodies - fastest[i - 1].report.activeBodies);
  }
}
console.log(`Rückführungsschritte: ${returnSteps}, Physik im Folgeschritt gegenüber dem Vorschritt im Mittel ${(returnDelta / Math.max(1, returnSteps)).toFixed(2)} ms, zusätzlich wache Körper danach im Mittel ${(wakeAfterReturn / Math.max(1, returnSteps)).toFixed(1)}`);
