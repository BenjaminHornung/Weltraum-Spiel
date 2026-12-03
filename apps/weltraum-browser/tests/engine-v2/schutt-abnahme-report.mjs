import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { gunzipSync } from "node:zlib";
import { isSchuttQuiet } from "./schutt-audit.mjs";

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
const rxSources = ["rx", "nachmessung", "nachmessung-rest"];
const correctedRoofSource = "ruhe-korrektur";
const host = (await Promise.all([...rxSources, correctedRoofSource].map(async folder =>
  (await optional(`${folder}/host.jsonl`) ?? "").trim().split(/\r?\n/).filter(Boolean).map(line => JSON.parse(line))))).flat();
const parallelActivities = await json("begleitlast.json") ?? [];
const overlapsRun = run => parallelActivities.filter(activity => Date.parse(activity.start) < Date.parse(run.finishedAt) &&
  Date.parse(activity.end) > Date.parse(run.begin));
const cutAudit = await json("trennschnitt-auswertung.json");

const scenes = await Promise.all(baseline.szenen.map(async ({ szene, ende }) => {
  const runs = await Promise.all([1, 2, 3].map(async repeat => {
    const relative = `${szene}/simd-6t-${repeat}.json`;
    let file, row;
    for (const source of rxSources) {
      file = `${source}/${relative}`;
      row = await json(file);
      if (row) break;
    }
    if (!row) return null;
    let preliminaryRest;
    if (szene === "hall-roof" && row.schutt.quiet.quiet) {
      const step = row.schutt.quiet.step;
      const originalTrace = join(root, file.replace(/\.json$/, ".steps.json.gz"));
      const window = JSON.parse(gunzipSync(await readFile(originalTrace))).steps
        .map(item => item.report).filter(report => report.step > step - 30 && report.step <= step);
      if (window.length !== 30) throw new Error(`Missing original quiet window: ${file}`);
      if (window.some(report => !isSchuttQuiet(report))) {
        const last = window.at(-1);
        preliminaryRest = { file, step, bodyCells: last.bodyCells,
          lastReturnWorkUnits: last.returnWorkUnits, lastReturnMs: last.returnMs,
          maxReturnColliderWorkUnits: Math.max(...window.map(report => report.returnColliderWorkUnits)),
          workingSteps: window.filter(report => !isSchuttQuiet(report)).length,
          endStep: row.endReplay.endStep, endHash: row.endReplay.stateHash,
          gates: row.schutt.gates, metrics: row.schutt.timing };
        const correctedFile = `${correctedRoofSource}/${relative}`;
        const corrected = await json(correctedFile);
        if (corrected) {
          if (JSON.stringify(corrected.fixedReplay) !== JSON.stringify(row.fixedReplay) ||
              corrected.expectedWasmSha256 !== row.expectedWasmSha256) {
            throw new Error(`Changed fixture or WASM in ${correctedFile}`);
          }
          row = corrected;
          file = correctedFile;
        } else {
          row.schutt.gates = { ...row.schutt.gates, quiet: false };
        }
      }
    }
    if (row.profile !== "schutt" || row.repeat !== repeat || row.fixture !== szene ||
        row.lane !== "simd-6t" || row.schutt?.latestComparableStep !== ende.schritt) {
      throw new Error(`Wrong profile, scene, repeat or comparable step in ${file}`);
    }
    const background = host.filter(sample => Date.parse(sample.start) < Date.parse(row.finishedAt) &&
      Date.parse(sample.end) > Date.parse(row.begin)).map(sample => sample.backgroundCpuPercent);
    const overlaps = overlapsRun(row);
    const auditedCut = cutAudit?.runs.find(run => run.summary === file && run.wasmSha256 === row.expectedWasmSha256);
    return {
      file, repeat, sha256: row.endReplay?.wasmSha256, endStep: row.endReplay?.endStep,
      endHash: row.endReplay?.stateHash, fixedReplay: row.fixedReplay,
      restStep: row.schutt.quiet.step,
      gates: auditedCut ? { ...row.schutt.gates, release: auditedCut.pass } : row.schutt.gates,
      metrics: row.schutt.timing,
      material: row.schutt.material, maxWaitSteps: row.schutt.maxWaitSteps, movement: row.firstMovement,
      separation: auditedCut ?? row.separation, images: row.schutt.images, materialErrors: row.schutt.materialErrors,
      readback: row.schutt.readback,
      preliminaryRest,
      begin: row.begin, finishedAt: row.finishedAt, overlaps,
      backgroundCpuPercent: background.length ? Math.max(...background) : null,
    };
  }));
  return { scene: szene, baseline: ende, runs };
}));
const runs = scenes.flatMap(({ runs }) => runs.filter(Boolean));
const unresolvedRestCorrections = runs.filter(run => run.preliminaryRest?.file === run.file);
const replay = await json("replays/abgleich.json");
const replayNode = await json("replays-node/abgleich-node-proben.json");
const d = await json("d/schutt-d.json");
const imageReview = await json("rx/bildsichtung.json");
const cutControlPath = "schnittkontrolle/hall-roof-cuts-control/simd-6t-1.json";
const cutControl = await json(cutControlPath);
const correctedControl = cutAudit?.runs.find(run => run.summary === cutControlPath && run.wasmSha256 === cutControl?.expectedWasmSha256);
if (cutControl && cutControl.profile !== "schutt-schnittkontrolle") {
  throw new Error("Unexpected Schutt cut-control profile");
}
const extended = (await Promise.all(["F4", "hall-roof-cuts"].map(async scene => {
  const file = `verlaengert/${scene}/simd-6t-1.json`;
  const run = await json(file);
  return run ? { file, scene, stop: run.schutt.quiet, end: run.endReplay.endStep,
    progress: run.schutt.progress, overlaps: overlapsRun(run) } : null;
}))).filter(Boolean);
const matchesRepeats = scenes.every(scene => {
  const first = scene.runs[0];
  if (!first || scene.runs.some(run => !run ||
      JSON.stringify(run.fixedReplay) !== JSON.stringify(first.fixedReplay) ||
      JSON.stringify(run.material.vergleich) !== JSON.stringify(first.material.vergleich))) return false;
  const hashes = new Map();
  for (const run of scene.runs) {
    for (const { endStep, endHash } of run.preliminaryRest ? [run, run.preliminaryRest] : [run]) {
      if (!endStep || !endHash || (hashes.has(endStep) && hashes.get(endStep) !== endHash)) return false;
      hashes.set(endStep, endHash);
    }
  }
  const quietRuns = scene.runs.filter(run => run.gates.quiet);
  return quietRuns.every(run => JSON.stringify(run.material.ruhe) === JSON.stringify(quietRuns[0].material.ruhe));
});
const runTest = (f, complete = runs.length === 30) => runs.some(run => f(run) === false) ? false : complete ? true : null;
const A = replay?.probeComparisons?.some(lane => lane.cases.some(item => item.audit === false)) ||
  replay?.replayAudits?.some(audit => !audit.pass || audit.expectedSteps !== audit.checkedSteps) ? false
  : runTest(run => run.gates.a, runs.length === 30 && unresolvedRestCorrections.length === 0 && replay?.replayAudits?.length === 410);
const D = d ? d.runs.length === 2 && d.runs.every(run => run.gateD) : null;
const J = replay ? replay.comparisonBase === comparisonBase && replay.casesPerLane === 42 &&
  replay.probeCasesPerLane === 9 && replay.runsPerCase === 2 && replay.comparisons.length === 420 &&
  replay.probeComparisons.length === 10 && replay.probeComparisons.every(lane => lane.cases.length === 9) &&
  replay.divergences.length === 0 && (runs.length < 30 || matchesRepeats) : null;
const machineK = runTest(run => Boolean(run.sha256 && run.endStep && run.backgroundCpuPercent !== null) &&
  Object.entries(run.gates).every(([gate, value]) => gate === "a" || value !== false) &&
  Object.entries(run.preliminaryRest?.gates ?? {}).every(([gate, value]) =>
    gate === "a" || gate === "quiet" || value !== false));
const K = machineK === false || imageReview?.pass === false ? false
  : machineK === true && imageReview?.pass === true ? true : null;
const L = runTest(run => Object.values(run.material).every(accounts =>
  Object.values(accounts).every(stock => Number.isSafeInteger(stock.cells) && Number.isFinite(stock.massKg))),
  runs.length === 30 && unresolvedRestCorrections.length === 0);
const pass = value => value === true ? "PASS" : value === false ? "FAIL" : "NOT RUN";
const output = { baseline: comparisonBase, totalRxRuns: runs.length, gates: { A, D, J, K, L },
  machineK, imageReview, matchesRepeats, d, cutControl: correctedControl ?? cutControl?.separation, extended,
  nodeSchuttProbes: replayNode, scenes };
if (process.argv[3] === "--json") {
  console.log(JSON.stringify(output, null, 2));
  process.exit(0);
}
const format = value => typeof value === "number" && Number.isFinite(value) ? value.toFixed(3) : "–";
const failedK = gates => Object.entries(gates).filter(([name, value]) => name !== "a" && value === false)
  .map(([name]) => name).join(", ") || "–";
const stockOrder = ["initial", "fixed", "loose", "bodies", "flight", "directRemoved", "unspawned", "implicitLost"];
const oldOrder = ["anfang", "fest", "lose", "koerper", "partikel", "direktEntfernt", "nichtErzeugt", "implizitVerloren"];
const line = values => "| " + values.join(" | ") + " |";
console.log([
  "# Schutt 1 · Abnahmeauszug",
  "",
  `RX-Rohdaten für ${runs.length}/30 vorgesehene Läufe. Vergleichsbasis \`${comparisonBase}\`.`,
  `K automatisch ${pass(machineK)}. Bildsichtung Kugelfall und Viadukt ${pass(imageReview?.pass)}.`,
  replay ? `[J-Prüfsummen und neue Replay-Bindungen](replays/abgleich.json) · ${replay.comparisons.length} Vergleiche, ${replay.replayAudits.length} geprüfte Produkt-Worker-Wiedergaben.` : "",
  replay?.reusedFiles?.length ? `[Erstlauf bis zum Chrome-Abbruch](replays/konsole.txt) · [Fortsetzung](replays/nachlauf/konsole.txt) mit ${replay.reusedFiles.length} weiterverwendeten Nachweisdateien.` : "",
  replayNode ? `[WASM-Proben in Node](replays-node/abgleich-node-proben.json) ${pass(replayNode.pass)}. J umfasst zusätzlich die Produkt-Worker-Replays.` : "",
  cutControl ? `[Separater Kontrolllauf mit 112 Schnitten](${cutControlPath}) · Übernahme ${cutControl.separation?.committedAt ?? "–"}, Freigabe ${correctedControl?.firstReleaseStep ?? cutControl.separation?.firstTerrainRelease ?? "–"}. Die Hauptserie umfasst weiterhin ${runs.length} Läufe.`
    : "Der Präfixlauf des Ausgangsstands ist eine historische Bestätigung. In der Hauptserie werden die 600 Schnitte gemessen.",
  cutAudit ? "[Freigaben aus den Schrittrohdaten](trennschnitt-auswertung.json). Die ursprünglichen Ergebnisdateien dokumentieren die erste Auswertung mit dem Standprüfungszähler." : "",
  ...extended.map(run => {
    const last = run.progress.at(-1);
    const overlaps = run.overlaps.map(activity => `${activity.name} (${activity.start} bis ${activity.end})`).join(", ");
    return `[Verlängerte Beobachtung ${run.scene}](${run.file}) bis Schritt ${run.end}. ${run.stop.quiet ? "Ruhe erreicht" : "Ruhe nicht erreicht"}, ${last.particleCells} Paketzellen und ${last.looseActiveCells} offene lose Arbeitspositionen. Die Nachläufe mit Zwischenaufzeichnung sind außerhalb der Hauptserie.${overlaps ? ` Überlappung: ${overlaps}.` : ""}`;
  }),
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
    failedK(run.gates),
    run.images.filter(image => image.file).map(image => `[${image.name}](${run.file.slice(0, run.file.lastIndexOf("/"))}/${image.file})`).join(", ") || "–",
  ]) : line([scene, i + 1, ...Array(9).fill("–")]))),
  "",
  ...runs.filter(run => run.overlaps.length).map(run => `- [${run.file}](${run.file}) überlappt ${run.overlaps.map(
    activity => `${activity.name} (${activity.start} bis ${activity.end})`).join(", ")}.`),
  ...runs.filter(run => run.preliminaryRest).map(run => {
    const earlier = run.preliminaryRest;
    return `- [Vorläufiges Hallendach-Ende ${run.repeat}](${earlier.file}) bei Schritt ${earlier.step}. ` +
      `In ${earlier.workingSteps}/30 Schritten lief noch Arbeit. ` +
      `Der letzte Schritt hatte ${earlier.lastReturnWorkUnits} Einheiten Rückgabearbeit bei ${earlier.bodyCells} Körperzellen. ` +
      (run.file === earlier.file ? "Der korrigierte Lauf steht aus." : `[Korrigierter Lauf](${run.file}) bis ${run.endStep}.`);
  }),
  ...(runs.some(run => run.preliminaryRest) ? [
    "",
    "### Hallendach · Ursprüngliche Zeitmessungen",
    "",
    "Die Zeitmessungen enden am ursprünglich angenommenen Ruhefenster. Seine K-Einstufung steht unverändert in den verlinkten Rohdaten. Die Tabelle oben führt den korrigierten Ruhe- und Endstand auf, sobald er vorliegt.",
    "",
    "| Lauf | Replayende | Kern max. ms | Eigenzeit p99,9 / max. ms | Schlechtestes 60er-Mittel ms | Bildabstand p95 / max. ms | Ursprünglich verfehlte K-Kriterien |",
    "|---|---:|---:|---|---:|---|---|",
    ...runs.filter(run => run.preliminaryRest).map(run => {
      const { file, endStep, metrics, gates } = run.preliminaryRest;
      return line([`[${run.repeat}](${file})`, endStep, format(metrics.totalMaxMs),
        `${format(metrics.ownP999Ms)} / ${format(metrics.ownMaxMs)}`, format(metrics.worstSecondMeanMs),
        `${format(metrics.frameP95Ms)} / ${format(metrics.frameMaxMs)}`, failedK(gates)]);
    }),
  ] : []),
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
