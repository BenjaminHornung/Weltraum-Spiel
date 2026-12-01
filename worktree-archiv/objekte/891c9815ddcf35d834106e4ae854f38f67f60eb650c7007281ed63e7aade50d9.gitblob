import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const source = process.argv[2] ?? "rohdaten-final.json";
const data = JSON.parse(readFileSync(new URL(source, import.meta.url), "utf8"));
const variants = ["mesh-cuboids", "voxels"];
const sizes = [8, 1024, 4063];
const bodies = [50, 200, 1000];
const editSizes = [1, 64, 5000];
const fields = ["settlingFailures", "stackFailures", "throughFloor", "nonFinite", "massFailures", "comFailures"];
const stats = values => {
  assert(values.length && values.every(Number.isFinite), "Missing or invalid measurements");
  const sorted = values.toSorted((a, b) => a - b);
  return [sorted[Math.ceil(sorted.length * 0.5) - 1], sorted[Math.ceil(sorted.length * 0.95) - 1], sorted.at(-1)];
};
const n = x => x.toFixed(3);
const triple = values => stats(values).map(n).join(" / ");
const measured = data.samples.filter(sample => !sample.warmup);
const valid = measured.filter(sample => !sample.error);

function cases(scene, variant, count, steps) {
  const group = valid.filter(sample => sample.scene === scene && sample.variant === variant);
  assert.equal(group.length, count, scene + "/" + variant);
  assert.equal(new Set(group.map(sample => sample.round)).size, count);
  for (const sample of group) assert.equal(sample.stepMs.length, steps);
  return group;
}

function outcome(sample) {
  return fields.some(key => sample.stability[key] > 0) || sample.impactTriggered === false
    || sample.edits.some(edit => edit.geometryBefore !== true || edit.geometryAfter !== false)
    || (sample.scene.startsWith("edit-") && sample.edits[0].publishedAfterStep !== false)
    || (sample.supportedDrop && (
      Math.abs(sample.supportedDrop.initialY - sample.supportedDrop.beforeEditY) > 0.01 ||
      sample.supportedDrop.beforeEditY - sample.supportedDrop.minAfterEditY < 0.15
    ));
}

function combinedSteps(sample) {
  const steps = sample.stepMs.slice();
  for (const edit of sample.edits) {
    assert(edit.step >= 0 && edit.step < steps.length);
    steps[edit.step] += edit.ms;
  }
  return steps;
}

const phase = ["S", "M", "L"].map(scene =>
  variants.map(variant => cases(scene, variant, data.rounds, data.steps)));
const occupancy = sizes.flatMap(blocks => bodies.flatMap(count => ["resting", "falling"].map(mode => ({
  blocks, count, mode,
  samples: variants.map(variant => cases([mode, count, blocks].join("-"), variant, data.rounds, data.steps)),
}))));
const edits = editSizes.map(cells => sizes.map(blocks => variants.map(variant => {
  const samples = cases("edit-" + cells + "-" + blocks, variant, data.editRounds, 4);
  assert(samples.every(sample => sample.edits.length === 1 && sample.edits[0].cells === cells && sample.unchangedStepMs.length === 12));
  return samples;
})));
assert.equal(measured.length, (3 + occupancy.length) * variants.length * data.rounds +
  editSizes.length * sizes.length * variants.length * data.editRounds);
assert(data.background.after, "Incomplete run");

const samplesFor = variant => valid.filter(sample => sample.variant === variant);
const failures = variants.map(variant => samplesFor(variant).filter(outcome));
const phaseP95 = phase.map(group => group.map(samples => stats(samples.flatMap(s => s.stepMs))[1]));
const combinedP95 = phase.map(group => group.map(samples => stats(samples.flatMap(combinedSteps))[1]));
const editMedians = edits.map(group => group.map(pair => stats(pair[1].map(s => s.edits[0].ms))[0]));
const ratios = editMedians.map(medians => Math.max(...medians) / Math.min(...medians));
const scalingOk = sizes.every((_, i) => editMedians[0][i] < editMedians[1][i] && editMedians[1][i] < editMedians[2][i]);
// Report effect size without treating sample equality as a proof of invariant complexity.
const largeToSmall = editMedians.map(medians => medians[2] / medians[0]);
const adjustedEdit = s => s.edits[0].ms + s.stepMs[0] - stats(s.unchangedStepMs)[0];
const includedStepRatios = edits.map(group => {
  const medians = group.map(pair => stats(pair[1].map(adjustedEdit))[0]);
  return medians[2] / medians[0];
});
const timeOk = phaseP95[1][1] <= 8 && phaseP95[2][1] <= 16;
const stable = failures[1].length === 0;

console.log("# V1 Physik unter Last\n");
console.log("Basis: \u0060" + data.planCommit + "\u0060. Aktiver Solver: \u0060" + data.solver + "\u0060, \u0060" + data.solverPackage + "\u0060. WASM-SHA-256: \u0060" + data.wasmSha256 + "\u0060.\n");
console.log("Rohdaten: [Hauptlauf](" + source + "), [erster vollständiger Lauf](rohdaten.json), [Pilot 1](pilot.json) und [Pilot 2](pilot-2.json). Der Hauptlauf enthält " +
  data.samples.length + " Variantenläufe, davon " + valid.length + " Messläufe und " + (data.samples.length - measured.length) + " Warmups. Hashes, Zeiten, Kontakte und Speicherwerte je Lauf stehen im JSON.\n");

console.log("## Schritte und Lastklassen\n");
console.log("Zeit in ms. Jede Zelle enthält p50 / p95 / Maximum aus " + data.rounds * data.steps +
  " Schritten je Variante. Perzentile verwenden den Rang ceil(p × n). Die Zeitmessung umfasst den Aufruf von World.step().");
console.log("Die letzte Spalte rechnet die Änderung zur Zeit des jeweils nächsten Schritts hinzu. Die Budgetgrenzen beziehen sich auf p95.\n");
console.log("| Klasse | Statische Blöcke | Dynamische Körper | Mesh + Quader | Voxel | p95 inkl. Änderung, Mesh / Voxel |");
console.log("| --- | ---: | ---: | ---: | ---: | ---: |");
phase.forEach((pair, i) => {
  const [a, b] = pair;
  const { statics, bodies } = a[0].counts;
  console.log("| " + ["S", "M", "L"][i] + " | " + statics + " | " + bodies + " | " +
    triple(a.flatMap(s => s.stepMs)) + " | " + triple(b.flatMap(s => s.stepMs)) + " | " + combinedP95[i].map(n).join(" / ") + " |");
});
console.log("\n| Statische Blöcke | Körper | Zustand | Mesh + Quader | Voxel | Kontaktpunkte max., Mesh / Voxel | RSS max. MiB, Mesh / Voxel |");
console.log("| ---: | ---: | --- | ---: | ---: | ---: | ---: |");
for (const { blocks, count, mode, samples } of occupancy) {
  console.log("| " + [blocks, count, mode === "resting" ? "ruhend" : "fallend",
    ...samples.map(group => triple(group.flatMap(s => s.stepMs))),
    samples.map(contactMaximum).join(" / "), samples.map(group => maxMemory(group, "rss")).join(" / ")].join(" | ") + " |");
}

console.log("\n## Änderungskosten\n");
console.log("Die isolierte Änderung trifft bei jeder Weltgröße dasselbe Zellmuster in denselben lokalen Blöcken. Zusätzliche Blöcke liegen abseits. Die Zahlen messen die JS/WASM-Aufrufe und die lokale Kollisionspflege. Die Welt ist bereits aufgebaut. Die letzte Spalte enthält die Median-Mehrkosten inklusive des nächsten Physikschritts. Dazu dient der Median von zwölf unveränderten Schritten pro Lauf als Bezug.\n");
console.log("| Zellen | Blöcke gesamt | Berührte Blöcke | Mesh + Quader ms | Voxel ms | Median inkl. zusätzlicher Schrittzeit, Mesh / Voxel |");
console.log("| ---: | ---: | ---: | ---: | ---: | ---: |");
edits.forEach((group, i) => group.forEach((pair, j) => {
  console.log("| " + [editSizes[i], sizes[j], pair[1][0].edits[0].affectedBlocks,
    ...pair.map(samples => triple(samples.map(s => s.edits[0].ms))),
    pair.map(samples => n(stats(samples.map(adjustedEdit))[0])).join(" / ")].join(" | ") + " |");
}));
console.log("\nÄnderungen in S, M und L sind eigene Lastfälle. Die Tabelle nennt die lokale Mutationszeit.\n");
console.log("| Klasse und Änderung | Zellen | Berührte Blöcke | Mesh + Quader ms | Voxel ms |");
console.log("| --- | ---: | ---: | ---: | ---: |");
phase.forEach((pair, i) => {
  for (const edit of pair[0][0].edits) {
    console.log("| " + [["S", "M", "L"][i] + " " + (edit.kind === "impact" ? "Aufprall" : "Start"),
      edit.cells, edit.affectedBlocks, ...pair.map(samples => triple(samples.map(s => s.edits.find(e => e.kind === edit.kind).ms)))].join(" | ") + " |");
  }
});

console.log("\n## Stabilität, Kontakte und Speicher\n");
console.log("Ruhekriterium nach sechs Simulationssekunden: höchstens 0,05 m/s und 0,1 rad/s. Der obere Körper eines stehenden Zweierstapels muss auf mindestens 1,5 Zellhöhen bleiben. Sein horizontaler Versatz darf höchstens eine halbe Zelle betragen. Der Bodendurchfall-Grenzwert ist y < −0,125 m über den gesamten Messlauf. Masse und lokaler Schwerpunkt werden gegen die vorhandene exakte Berechnung in \u0060preparePart\u0060 geprüft. Die Toleranzen betragen für Masse max(0,00001 kg, Masse × 0,00001) und für Schwerpunkt 0,00001 m.\n");
console.log("| Prüfung | Mesh + Quader | Voxel |");
console.log("| --- | ---: | ---: |");
for (const [key, label] of fields.map((key, i) => [key,
  ["Körper außerhalb der Ruhetoleranz", "Instabile stehende Stapel", "Körper unter Bodengrenze", "Nicht endliche Zustände", "Massenabweichungen", "Schwerpunktabweichungen"][i]])) {
  console.log("| " + [label, ...variants.map(variant => samplesFor(variant).reduce((sum, s) => sum + s.stability[key], 0))].join(" | ") + " |");
}
const maximum = (variant, key) => Math.max(...samplesFor(variant).map(s => s.stability[key])).toExponential(3);
console.log("| Maximale absolute Massenabweichung in kg | " + variants.map(v => maximum(v, "maxMassErrorKg")).join(" | ") + " |");
console.log("| Maximale Schwerpunktabweichung in m | " + variants.map(v => maximum(v, "maxComErrorM")).join(" | ") + " |");
console.log("| Läufe mit Stabilitäts- oder Geometriefehlern | " + failures.map(group => group.length).join(" | ") + " |");
console.log("\nKontakte zählen die Punkte der gemeldeten Manifolds an den Stichprobenschritten 0, 15, 30, 60, 120 und 359. Die Rohdaten enthalten getrennt potenzielle Paare und Solver-Kontaktpunkte. Der Speicherwert nennt das größte beobachtete RSS / die Kapazität des linearen WASM-Speichers in MiB. Die WASM-Instanz wird wiederverwendet und gibt ihre Kapazität zwischen Szenen nicht zurück.\n");
console.log("| Klasse | Kontaktpunkte max., Mesh / Voxel | Speicher Mesh MiB | Speicher Voxel MiB |");
console.log("| --- | ---: | ---: | ---: |");
function contactMaximum(samples) {
  return Math.max(...samples.flatMap(s => s.contacts.map(c => c.points)));
}
function maxMemory(samples, key) {
  return Math.round(Math.max(...samples.flatMap(s => [s.memory.ready[key], s.memory.final[key]])) / 1048576);
}
phase.forEach((pair, i) => console.log("| " + [["S", "M", "L"][i],
  pair.map(contactMaximum).join(" / "),
  ...pair.map(samples => ["rss", "wasmLinear"].map(key => maxMemory(samples, key)).join(" / "))].join(" | ") + " |"));
console.log("\nHöchste Speicherstichprobe der ganzen Messmatrix (RSS / WASM): " +
  variants.map(v => ["rss", "wasmLinear"].map(key => maxMemory(samplesFor(v), key)).join(" / ")).join(" MiB und ") + " MiB.\n");
for (const [i, group] of failures.entries()) {
  if (group.length) console.log("- " + variants[i] + " auffällig in " + [...new Set(group.map(s => s.scene))].join(", ") + ".");
}

console.log("\n## Rechner und Hintergrundlast\n");
const before = data.background.before, after = data.background.after;
const pct = value => value?.toFixed(1) ?? "n. e.";
const ram = (data.totalRamBytes / 1073741824).toFixed(1);
const background = valid.map(sample => sample.host.otherBusyPercent).filter(Number.isFinite);
console.log(data.cpu + ", " + data.logicalCpus + " logische CPUs, " + ram + " GiB RAM, Windows " + data.osRelease + ", Node " + data.node + ".");
console.log("CPU-Gesamtlast über je zwei Sekunden vor und nach dem Lauf: " + pct(before.systemBusyPercent) + " % und " + pct(after.systemBusyPercent) + " %.");
console.log("Geschätzte CPU-Last anderer Prozesse während der Messfälle: p50 / p95 / Maximum " +
  stats(background).map(pct).join(" / ") + " %. Die Schätzung zieht die CPU-Zeit des Messprozesses von den systemweiten Zählerdifferenzen ab.");
console.log("V1 lief in Node ohne Browser oder Renderer. Browserversion, GPU-Auswahl, Bildwiederholrate und der Vergleich mit 20 FPS entfallen für diesen Lauf.\n");

console.log("## Entscheidungsregel\n");
console.log("- Schrittbudget M/L " + (timeOk ? "bestanden" : "verfehlt") + ". Voxel p95 " + n(phaseP95[1][1]) +
  " ms / " + n(phaseP95[2][1]) + " ms gegenüber 8 ms / 16 ms.");
console.log("- Stabilitätsprüfungen " + (stable ? "bestanden" : "verfehlt") + ". " + failures[1].length + " auffällige Voxel-Messläufe.");
console.log("- Bei fester Weltgröße " + (scalingOk ? "steigen" : "steigen nicht durchgehend") +
  " die Medianzeiten mit der Zellzahl. Verhältnis 4.063 zu 8 Blöcken für 1/64/5.000 Zellen: " +
  largeToSmall.map(n).join(" / ") + ". Größter zu kleinster Median über alle Weltgrößen: " + ratios.map(n).join(" / ") + ".");
console.log("- Einschließlich der zusätzlichen Schrittzeit beträgt das Verhältnis 4.063 zu 8 Blöcken " + includedStepRatios.map(n).join(" / ") + ".");
