import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const root = resolve(process.argv[2] ?? "");
if (!process.argv[2] || (process.argv[3] && process.argv[3] !== "--json")) {
  throw new Error("Usage: schutt-abnahme-report.mjs <Rohdatenordner> [--json]");
}
const baselinePath = new URL("../../../../docs/hestia/engine-v2/phase-4/schutt-1/rohdaten/bestand/ausgangsbilanz.json", import.meta.url);
const baseline = JSON.parse(await readFile(baselinePath, "utf8"));
const comparisonBase = "c7a08a1c7ef44656f607e7792a62855f8289b341";
if (baseline.ausgangscommit !== comparisonBase || baseline.szenen.length !== 10) {
  throw new Error("Unexpected Schutt baseline");
}
const optional = file => readFile(join(root, file), "utf8").catch(error => {
  if (error.code === "ENOENT") return null;
  throw error;
});
const json = async file => JSON.parse(await optional(file) ?? "null");
const host = (await optional("rx/host.jsonl") ?? "").trim().split(/\r?\n/).filter(Boolean).map(line => JSON.parse(line));

const scenes = await Promise.all(baseline.szenen.map(async ({ szene, ende }) => {
  const runs = await Promise.all([1, 2, 3].map(async repeat => {
    const file = `rx/${szene}/simd-6t-${repeat}.json`;
    const row = await json(file);
    if (!row) return null;
    if (row.profile !== "schutt" || row.repeat !== repeat || row.fixture !== szene ||
        row.lane !== "simd-6t" || row.schutt?.latestComparableStep !== ende.schritt) {
      throw new Error(`Wrong profile, scene, repeat or comparable step in ${file}`);
    }
    const background = host.filter(sample => Date.parse(sample.start) < Date.parse(row.finishedAt) &&
      Date.parse(sample.end) > Date.parse(row.begin)).map(sample => sample.backgroundCpuPercent);
    return {
      file, repeat, sha256: row.endReplay?.wasmSha256, endStep: row.endReplay?.endStep, fixedReplay: row.fixedReplay,
      restStep: row.schutt.quiet.step, gates: row.schutt.gates, metrics: row.schutt.timing,
      material: row.schutt.material, maxWaitSteps: row.schutt.maxWaitSteps, movement: row.firstMovement,
      separation: row.separation, images: row.schutt.images, materialErrors: row.schutt.materialErrors,
      backgroundCpuPercent: background.length ? Math.max(...background) : null,
    };
  }));
  return { scene: szene, baseline: ende, runs };
}));
const runs = scenes.flatMap(({ runs }) => runs.filter(Boolean));
const replay = await json("replays/abgleich.json");
const d = await json("d/schutt-d.json");
const imageReview = await json("rx/bildsichtung.json");
const cutControlPath = "schnittkontrolle/hall-roof-cuts-control/simd-6t-1.json";
const cutControl = await json(cutControlPath);
if (cutControl && cutControl.profile !== "schutt-schnittkontrolle") {
  throw new Error("Unexpected Schutt cut-control profile");
}
const matchesRepeats = scenes.every(scene => {
  const first = scene.runs[0];
  return first && scene.runs.every(run => run &&
    JSON.stringify(run.fixedReplay) === JSON.stringify(first.fixedReplay) &&
    JSON.stringify(run.material.vergleich) === JSON.stringify(first.material.vergleich) &&
    JSON.stringify(run.material.ruhe) === JSON.stringify(first.material.ruhe));
});
const runTest = (f, complete = runs.length === 30) => runs.some(run => f(run) === false) ? false : complete ? true : null;
const A = replay?.probeComparisons?.some(lane => lane.cases.some(item => item.audit === false)) ? false
  : runTest(run => run.gates.a, runs.length === 30 && Boolean(replay));
const D = d ? d.runs.length === 2 && d.runs.every(run => run.gateD) : null;
const J = replay ? replay.comparisonBase === comparisonBase && replay.casesPerLane === 42 &&
  replay.probeCasesPerLane === 9 && replay.runsPerCase === 2 && replay.comparisons.length === 420 &&
  replay.probeComparisons.length === 10 && replay.probeComparisons.every(lane => lane.cases.length === 9) &&
  replay.divergences.length === 0 && (runs.length < 30 || matchesRepeats) : null;
const machineK = runTest(run => Boolean(run.sha256 && run.endStep && run.backgroundCpuPercent !== null) &&
  Object.entries(run.gates).every(([gate, value]) => gate === "a" || value !== false));
const K = machineK === false || imageReview?.pass === false ? false
  : machineK === true && imageReview?.pass === true ? true : null;
const L = runTest(run => Object.values(run.material).every(accounts =>
  Object.values(accounts).every(stock => Number.isSafeInteger(stock.cells) && Number.isFinite(stock.massKg))));
const pass = value => value === true ? "PASS" : value === false ? "FAIL" : "NOT RUN";
const output = { baseline: comparisonBase, totalRxRuns: runs.length, gates: { A, D, J, K, L },
  machineK, imageReview, matchesRepeats, d, cutControl: cutControl?.separation, scenes };
if (process.argv[3] === "--json") {
  console.log(JSON.stringify(output, null, 2));
  process.exit(0);
}
const format = value => typeof value === "number" && Number.isFinite(value) ? value.toFixed(3) : "–";
const stockOrder = ["initial", "fixed", "loose", "bodies", "flight", "directRemoved", "unspawned", "implicitLost"];
const oldOrder = ["anfang", "fest", "lose", "koerper", "partikel", "direktEntfernt", "nichtErzeugt", "implizitVerloren"];
const line = values => "| " + values.join(" | ") + " |";
console.log([
  "# Schutt 1 · Abnahmeauszug",
  "",
  `RX-Rohdaten für ${runs.length}/30 vorgesehene Läufe. Vergleichsbasis \`${comparisonBase}\`.`,
  `K automatisch ${pass(machineK)}. Bildsichtung Kugelfall und Viadukt ${pass(imageReview?.pass)}.`,
  cutControl ? `[Separater Kontrolllauf mit 112 Schnitten](${cutControlPath}) · Übernahme ${cutControl.separation?.committedAt ?? "–"}, Freigabe ${cutControl.separation?.firstTerrainRelease ?? "–"}. Die Hauptserie umfasst weiterhin ${runs.length} Läufe.`
    : "Der Präfixlauf des Ausgangsstands ist eine historische Bestätigung. In der Hauptserie werden die 600 Schnitte gemessen.",
  "",
  "| Prüfung | Ergebnis |",
  "|---|---|",
  ...Object.entries(output.gates).map(([name, value]) => line([name, pass(value)])),
  "",
  "## K · Alle RX-Wiederholungen",
  "",
  "| Szene | Lauf | Ruheschritt / Replayende | Kern max. ms | Eigenzeit p99,9 / max. ms | Schlechtestes 60er-Mittel ms | Bildabstand p95 / max. ms | Max. Wartealter Schritte | Fremdlast max. % | Verfehlte K-Kriterien | Bilder |",
  "|---|---|---|---:|---|---:|---|---:|---:|---|---|",
  ...scenes.flatMap(({ scene, runs }) => runs.map((run, i) => run ? line([
    scene, `[${i + 1}](${run.file})`, `${run.restStep} / ${run.endStep}`, format(run.metrics.totalMaxMs),
    `${format(run.metrics.ownP999Ms)} / ${format(run.metrics.ownMaxMs)}`, format(run.metrics.worstSecondMeanMs),
    `${format(run.metrics.frameP95Ms)} / ${format(run.metrics.frameMaxMs)}`,
    run.maxWaitSteps ?? "–", format(run.backgroundCpuPercent),
    Object.entries(run.gates).filter(([name, value]) => name !== "a" && value === false).map(([name]) => name).join(", ") || "–",
    run.images.filter(image => image.file).map(image => `[${image.name}](rx/${scene}/${image.file})`).join(", ") || "–",
  ]) : line([scene, i + 1, ...Array(9).fill("–")]))),
  "",
  "### Anzeigeprojektion",
  "",
  "Die Projektion erfasst die Übertragung aus WASM einschließlich der JS-Kopien. Die Zeitwerte hier gehen nicht in die Kernzeit-Gates ein.",
  "",
  "| Szene / Lauf | Proben | Größte Projektionen in ms @ Schritt | Größte Kernschritt-plus-Projektion in ms @ Schritt |",
  "|---|---:|---|---|",
  ...scenes.flatMap(({ scene, runs }) => runs.filter(Boolean).map(run => {
    const peaks = (name, field) => run.metrics[name]?.map(row => `${format(row[field])} @ ${row.step}`).join(", ") || "–";
    return line([`${scene} / ${run.repeat}`, run.metrics.projectionSamples ?? "–",
      peaks("largestProjections", "projectionMs"), peaks("largestCoreAndProjection", "coreAndProjectionMs")]);
  })),
  "",
  "## L · Wohin ging das Material",
  "",
  "Konten in Zellen. Die Altzeile und der Vergleichsschritt verwenden denselben Schritt. Die letzte Zeile pro Lauf zeigt den späteren tatsächlich erfassten Replaystand.",
  "",
  "| Szene | Stand | Schritt | Anfang | Fest | Lose¹ | Körper | Partikel/Pakete | Direkt entfernt | Nicht erzeugt | Verloren |",
  "|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|",
  ...scenes.flatMap(({ scene, baseline, runs }) => [
    line([scene, "c7a08a1c", baseline.schritt, ...oldOrder.map(name => baseline.zellen[name])]),
    ...runs.flatMap((run, i) => run ? [
      line([scene, `Vergleich ${i + 1}`, baseline.schritt, ...stockOrder.map(name => run.material.vergleich[name].cells)]),
      line([scene, `${run.gates.quiet ? "Ruhe" : "Ende"} ${i + 1}`, run.endStep, ...stockOrder.map(name => run.material.ruhe[name].cells)]),
    ] : []),
  ]),
  "",
  "¹ Der Ausgangsstand führte kein eigenes Konto für lose Zellen. Die Altwerte stehen im versiegelten [Ausgangsbestand](../bestand/ausgangsbilanz.json).",
].join("\n"));
