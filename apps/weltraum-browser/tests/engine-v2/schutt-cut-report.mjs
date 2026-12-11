import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { gunzipSync } from "node:zlib";

assert.ok(process.argv[2], "Usage: schutt-cut-report.mjs <Rohdatenordner>");
const root = resolve(process.argv[2]);
const ids = [
  ...[1, 2, 3].map(run => `rx/hall-roof-cuts/simd-6t-${run}`),
  "schnittkontrolle/hall-roof-cuts-control/simd-6t-1",
];
const runs = [];
for (const id of ids) {
  const [summary, compressed] = await Promise.all([
    readFile(join(root, id + ".json")).then(JSON.parse),
    readFile(join(root, id + ".steps.json.gz")),
  ]);
  const { steps } = JSON.parse(gunzipSync(compressed));
  const cut = summary.fixedReplay.commands.find(edit => edit.step === 112);
  assert.deepEqual(cut, { step: 112, kind: "cut", cell: [132, 38, 16] });
  const { initiallyOccupied, committedAt } = summary.separation;
  const observed = initiallyOccupied && Number.isSafeInteger(committedAt) && committedAt >= cut.step;
  const released = steps.find(({ report }, i) => observed && report.step >= committedAt &&
    report.releasedBodies > 0 && report.fragmentCellsTotal > (steps[i - 1]?.report.fragmentCellsTotal ?? 0));
  const step = released?.report.step ?? null;
  const cells = step === null ? 0 : released.report.fragmentCellsTotal - (steps[step - 2]?.report.fragmentCellsTotal ?? 0);
  const delay = step === null ? null : step - committedAt;
  runs.push({ source: id + ".steps.json.gz", summary: id + ".json", wasmSha256: summary.expectedWasmSha256,
    prefix: id.startsWith("schnittkontrolle/"), cut, initiallyOccupied, committedAt,
    firstReleaseStep: step, releasedCells: cells, delay, pass: observed && delay !== null && delay <= 120 });
}
assert.equal(new Set(runs.map(run => run.wasmSha256)).size, 1, "control and full runs require the same WASM build");
const control = runs.find(run => run.prefix);
for (const run of runs) {
  run.delayFromControl = control.pass && run.firstReleaseStep !== null ? run.firstReleaseStep - control.committedAt : null;
}
console.log(JSON.stringify({
  method: "Erster Bericht mit releasedBodies>0 und Zunahme von fragmentCellsTotal ab der nachgewiesenen Schnittübernahme. stabilityReleasedCells misst eigenständig publizierte Standlösungen und ist kein Indikator für diese erste Freigabe.",
  runs, pass: control.pass && runs.every(run => run.pass && run.delayFromControl <= 120),
}, null, 2));
