import { readdirSync, statSync } from 'node:fs';
import { join, basename, dirname } from 'node:path';
import { loadSteps, split, kernelMs, PHASES } from './phases.mjs';

const root = process.argv[2];
const limit = Number(process.argv[3] ?? 25);
function find(dir, out = []) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) find(path, out);
    else if (name === 'browser.json' || /-r\d\.json$/.test(name)) out.push(path);
  }
  return out;
}
const groups = new Map();
for (const file of find(root).sort()) {
  const native = basename(file) !== 'browser.json';
  const label = native
    ? basename(file).replace(/-r\d\.json$/, '')
    : basename(dirname(dirname(file))).replace(/^(rtx|arc)-/, '').replace(/-uncapped.*/, '');
  const { steps } = loadSteps(file);
  const group = groups.get(label) ?? {
    files: 0, steps: 0, over: 0, overMs: 0, sums: Object.fromEntries(PHASES.map((p) => [p, 0])),
    physicsAlone: 0, kernelAlone: 0, withoutKernelStillOver: 0, dominant: {}, pureIdle: 0,
    maxTotal: 0, wallOver: 0, perFileOver: [],
  };
  groups.set(label, group);
  group.files += 1;
  let fileOver = 0;
  for (const { report, wallMs } of steps) {
    group.steps += 1;
    if (wallMs !== null && wallMs > limit) group.wallOver += 1;
    if (report.totalMs <= limit) continue;
    fileOver += 1;
    const parts = split(report);
    group.over += 1;
    group.overMs += report.totalMs;
    group.maxTotal = Math.max(group.maxTotal, report.totalMs);
    for (const phase of PHASES) group.sums[phase] += parts[phase];
    const kernel = kernelMs(parts);
    if (parts.physics > limit) group.physicsAlone += 1;
    if (kernel > limit) group.kernelAlone += 1;
    if (report.totalMs - kernel > limit) group.withoutKernelStillOver += 1;
    if (report.workUnits === 0 && kernel < 0.5) group.pureIdle += 1;
    const top = PHASES.reduce((a, b) => (parts[a] >= parts[b] ? a : b));
    group.dominant[top] = (group.dominant[top] ?? 0) + 1;
  }
  group.perFileOver.push(fileOver);
}
for (const [label, g] of groups) {
  console.log(`\n== ${label}: ${g.files} Läufe, ${g.steps} Schritte, ${g.over} Schritte > ${limit} ms (je Lauf: ${g.perFileOver.join(',')}), längster ${g.maxTotal.toFixed(1)} ms, Worker-Wandzeit > ${limit}: ${g.wallOver}`);
  if (g.over === 0) continue;
  const shares = PHASES.map((p) => [p, g.sums[p]]).filter(([, ms]) => ms > 0.005 * g.overMs)
    .sort((a, b) => b[1] - a[1])
    .map(([p, ms]) => `${p} ${(100 * ms / g.overMs).toFixed(1)}%`).join(', ');
  console.log(`   Zeitanteile in diesen Schritten: ${shares}`);
  console.log(`   Physik allein > ${limit}: ${g.physicsAlone}; Kernarbeit allein > ${limit}: ${g.kernelAlone}; ohne jede Kernarbeit weiter > ${limit}: ${g.withoutKernelStillOver}; ohne Kernarbeit im Schritt (workUnits=0): ${g.pureIdle}`);
  console.log(`   größte Phase je Schritt: ${Object.entries(g.dominant).sort((a, b) => b[1] - a[1]).map(([p, n]) => `${p} ${n}`).join(', ')}`);
}
