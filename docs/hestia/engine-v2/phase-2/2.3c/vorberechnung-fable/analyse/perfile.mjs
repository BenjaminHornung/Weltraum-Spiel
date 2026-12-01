// Summen je Lauf: Physik, Kernarbeit, Rest; Verteilung der Physikzeit.
import { readdirSync, statSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { loadSteps, split, kernelMs } from './phases.mjs';

const root = process.argv[2];
const filter = process.argv[3] ?? '';

function find(dir, out = []) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) find(path, out);
    else if (name === 'browser.json' || /-r\d\.json$/.test(name)) out.push(path);
  }
  return out;
}

function shortName(file) {
  const parts = relative(root, file).split(sep);
  return parts.length > 2 ? `${parts[0]}/${parts[1]}` : parts.join('/');
}

const quantile = (sorted, p) => sorted[Math.min(sorted.length - 1, Math.floor(p * sorted.length))];

console.log('Datei | Schritte | >16.7 | >25 | längster | Summe Physik ms | Summe Kern ms | Summe Rest ms | Physik p50/p95/p99 | max wach | max bewegt | Schritte wach>=80');
for (const file of find(root).sort()) {
  if (!shortName(file).includes(filter)) continue;
  const { steps } = loadSteps(file);
  let over16 = 0;
  let over25 = 0;
  let longest = 0;
  let physics = 0;
  let kernel = 0;
  let other = 0;
  let maxActive = 0;
  let maxMoving = 0;
  let dense = 0;
  const physicsList = [];
  for (const { report } of steps) {
    const parts = split(report);
    over16 += report.totalMs > 16.7;
    over25 += report.totalMs > 25;
    longest = Math.max(longest, report.totalMs);
    physics += parts.physics;
    kernel += kernelMs(parts);
    other += parts.other;
    physicsList.push(parts.physics);
    maxActive = Math.max(maxActive, report.activeBodies);
    maxMoving = Math.max(maxMoving, report.movingBodies);
    dense += report.activeBodies >= 80;
  }
  physicsList.sort((a, b) => a - b);
  console.log([
    shortName(file), steps.length, over16, over25, longest.toFixed(1),
    physics.toFixed(0), kernel.toFixed(0), other.toFixed(0),
    [0.5, 0.95, 0.99].map((p) => quantile(physicsList, p).toFixed(1)).join('/'),
    maxActive, maxMoving, dense,
  ].join(' | '));
}
