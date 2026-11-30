// Vergleicht Läufe desselben Falls ab dem Eingriffsschritt: Wo weichen die
// deterministischen Kennzahlen (Körper, Zellen, Arbeitseinheiten) zuerst ab?
import { readdirSync, statSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { loadSteps } from './phases.mjs';

const root = process.argv[2];
const filter = process.argv[3];

function find(dir, out = []) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) find(path, out);
    else if (name === 'browser.json' || /-r\d\.json$/.test(name)) out.push(path);
  }
  return out;
}

const signature = (r) => [
  r.removedCells, r.newBodies, r.bodyCount, r.activeBodies, r.movingBodies, r.returnedBodies,
  r.terrainCells, r.bodyCells, r.workUnits, r.physicsSubsteps, r.releaseQueueLength,
  r.stabilityReleasedCells, r.impactBodyFragments,
].join(',');

const runs = [];
for (const file of find(root).sort()) {
  const parts = relative(root, file).split(sep);
  const name = parts.length > 2 ? `${parts[0]}/${parts[1]}` : parts.join('/');
  if (!name.includes(filter)) continue;
  const { steps } = loadSteps(file);
  const edit = steps.findIndex(({ report }) => report.removedCells > 0);
  runs.push({ name, steps, edit });
}
const reference = runs[0];
for (const run of runs) {
  const first = run.steps[0].report.step;
  const editStep = run.edit < 0 ? null : run.steps[run.edit].report.step;
  let offset = 0;
  let diverged = null;
  if (run.edit >= 0 && reference.edit >= 0) {
    while (reference.edit + offset < reference.steps.length && run.edit + offset < run.steps.length) {
      const a = reference.steps[reference.edit + offset].report;
      const b = run.steps[run.edit + offset].report;
      if (signature(a) !== signature(b)) {
        diverged = { offset, reference: signature(a), run: signature(b) };
        break;
      }
      offset += 1;
    }
  }
  const stepNumbers = run.steps.map(({ report }) => report.step);
  const gaps = stepNumbers.slice(1).filter((step, index) => step !== stepNumbers[index] + 1).length;
  console.log(`${run.name}: erster Schritt ${first}, Eingriff in Schritt ${editStep}, Lücken in der Schrittfolge ${gaps}, ` +
    (diverged ? `erste Abweichung ${diverged.offset} Schritte nach Eingriff\n     Referenz ${diverged.reference}\n     Lauf     ${diverged.run}` : `gleich über ${offset} Schritte`));
}
