// Listet die längsten Schritte eines Laufs mit Phasenzerlegung und Zustand.
import { readdirSync, statSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { loadSteps, split, PHASES } from './phases.mjs';

const root = process.argv[2];
const filter = process.argv[3];
const top = Number(process.argv[4] ?? 8);
const limit = Number(process.argv[5] ?? 25);

function find(dir, out = []) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) find(path, out);
    else if (name === 'browser.json' || /-r\d\.json$/.test(name)) out.push(path);
  }
  return out;
}

for (const file of find(root).sort()) {
  const parts = relative(root, file).split(sep);
  const name = parts.length > 2 ? `${parts[0]}/${parts[1]}` : parts.join('/');
  if (!name.includes(filter)) continue;
  const { steps } = loadSteps(file);
  const long = steps.filter(({ report }) => report.totalMs > limit)
    .sort((a, b) => b.report.totalMs - a.report.totalMs).slice(0, top);
  console.log(`\n== ${name}: ${long.length} gezeigt`);
  for (const { report } of long) {
    const split_ = split(report);
    const phases = PHASES.filter((phase) => split_[phase] >= 0.5)
      .sort((a, b) => split_[b] - split_[a])
      .map((phase) => `${phase} ${split_[phase].toFixed(1)}`).join(', ');
    console.log(`  Schritt ${report.step}: ${report.totalMs.toFixed(1)} ms | ${phases} | wach ${report.activeBodies} bewegt ${report.movingBodies} Körper ${report.bodyCount} neu ${report.newBodies} zurück ${report.returnedBodies} Teilschritte ${report.physicsSubsteps} Arbeit ${report.workUnits}/${report.workBudgetUnits} Schlange ${report.releaseQueueLength} entfernt ${report.removedCells}`);
  }
}
