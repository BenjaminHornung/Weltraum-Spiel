// Zerlegt jeden Simulationsschritt in nicht überlappende Phasen und summiert
// für Schritte über einer Grenze. Liest native (stepTimes) und Browser-Dateien
// (runs[0].measurements.steps[].report).
import { readFileSync } from 'node:fs';

export function loadSteps(file) {
  const data = JSON.parse(readFileSync(file, 'utf8'));
  if (Array.isArray(data.stepTimes)) {
    return { steps: data.stepTimes.map((report) => ({ report, wallMs: null })), meta: data };
  }
  const run = data.runs[0];
  return {
    steps: run.measurements.steps.map((entry) => ({
      report: entry.report,
      wallMs: entry.endedAt - entry.startedAt,
    })),
    meta: run,
  };
}

export const PHASES = [
  'physics', 'generate', 'apply', 'editCollider', 'stability', 'connectivity',
  'formation', 'releaseCollider', 'releaseInsert', 'returnRaster', 'returnCollider',
  'impactPlan', 'impactTransfer', 'other',
];

export function split(report) {
  const released = report.releaseMs > 0;
  const parts = {
    physics: report.physicsMs,
    generate: report.generateMs,
    apply: report.applyMs,
    stability: report.stabilityMs ?? 0,
    connectivity: report.connectivityMs,
    formation: report.formationMs,
    releaseCollider: report.releaseColliderMs,
    releaseInsert: released ? Math.max(0, report.rapierTransferMs - report.releaseColliderMs) : 0,
    editCollider: released ? 0 : report.rapierTransferMs,
    returnRaster: Math.max(0, report.returnMs - report.returnColliderMs),
    returnCollider: report.returnColliderMs,
    impactPlan: report.impactBodyPlanningMs,
    impactTransfer: report.impactBodyTransferMs,
  };
  const known = Object.values(parts).reduce((sum, value) => sum + value, 0);
  parts.other = Math.max(0, report.totalMs - known);
  return parts;
}

export function kernelMs(parts) {
  return PHASES.filter((phase) => phase !== 'physics' && phase !== 'other')
    .reduce((sum, phase) => sum + parts[phase], 0);
}
