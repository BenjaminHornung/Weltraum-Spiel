export const fallProbeJobs = [10_000, 80_000].map(cells => ({ name: `Schutt-Fall-${cells}`, rubbleProbeCells: cells }));

export const schuttProbeJobs = [
  ...fallProbeJobs,
  ...["B", "E"].map(kind => ({ name: `Schutt-${kind}`, rubbleCase: kind })),
  ...["F", "G", "H1", "H2", "I"].map(kind => ({ name: `Schutt-${kind}`, rubbleWorldCase: kind })),
];

export function probeTrace(run) {
  return JSON.stringify(run.cases.map(item => ({
    name: item.name, hash: item.hash, state: item.probe.steps ?? item.probe,
  })), (key, value) => (key === "ms" || key === "phaseTimings" || key.endsWith("Ms")) ? undefined : value);
}
