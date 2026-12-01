// Verzögerung vom Eingriff bis zur ersten Bewegung und Arbeitseinheiten je Phase.
import { loadSteps, split } from './phases.mjs';

for (const file of process.argv.slice(2)) {
  const { steps } = loadSteps(file);
  const reports = steps.map(({ report }) => report);
  const edit = reports.find((r) => r.removedCells > 0);
  if (!edit) continue;
  const after = reports.filter((r) => r.step >= edit.step);
  const firstStability = after.find((r) => r.stabilityReleasedCells > 0);
  const firstBody = after.find((r) => r.newBodies > 0);
  const firstMoving = after.find((r) => r.movingBodies > 0);
  const window = after.filter((r) => r.step <= (firstBody?.step ?? edit.step));
  const units = window.reduce((sum, r) => sum + r.workUnits, 0);
  const phaseMs = { stability: 0, connectivity: 0, generate: 0, formation: 0 };
  for (const r of window) {
    const parts = split(r);
    for (const phase of Object.keys(phaseMs)) phaseMs[phase] += parts[phase];
  }
  console.log(`${file.split(/[\\/]/).slice(-1)[0]}: Eingriff ${edit.step} (${edit.removedCells} Zellen), Standprüfung löst in ${firstStability?.step ?? '-'} (${firstStability?.stabilityReleasedCells ?? 0} Zellen), erster Körper ${firstBody?.step ?? '-'}, erste Bewegung ${firstMoving?.step ?? '-'}; ` +
    `bis zum ersten Körper ${units} Arbeitseinheiten, ` +
    Object.entries(phaseMs).map(([phase, ms]) => `${phase} ${ms.toFixed(1)} ms`).join(', '));
}
