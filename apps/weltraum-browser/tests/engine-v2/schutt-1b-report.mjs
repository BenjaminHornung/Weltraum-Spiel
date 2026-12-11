import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

const root = process.argv[2];
assert.ok(root, "Pass the RX output directory containing one folder per scene");
const checks = process.argv.includes("--checks");
const revision = "87f242df3b681b92a60a9c81cc853740ce4aac26";
const archive = "docs/hestia/engine-v2/phase-4/schutt-1/rohdaten/abnahme/matrix.json";
const old = JSON.parse(execFileSync("git", ["show", revision + ":" + archive], {
  cwd: new URL("../../../../", import.meta.url), encoding: "utf8", maxBuffer: 8 * 1024 * 1024,
}));
const stocks = ["initial", "fixed", "loose", "bodies", "flight", "directRemoved", "unspawned", "implicitLost"];
const parseHost = contents => contents.trim().split(/\r?\n/).filter(Boolean).map(line => JSON.parse(line));
const readHost = async (file, optional = false) => {
  try { return parseHost(await readFile(join(root, file), "utf8")); }
  catch (error) {
    if (optional && error.code === "ENOENT") return [];
    throw error;
  }
};
const [host, followupHost] = await Promise.all([
  readHost("host.jsonl"), readHost("nachmessung/host.jsonl", true),
]);
host.push(...followupHost);
const material = [], metrics = [], checkRows = [], repeatDifferences = [], wasmHashes = new Set();
for (const scene of old.scenes) {
  assert.equal(scene.runs.length, 3);
  const hashesByStep = new Map();
  let fixedHash, quietStock;
  for (const prior of scene.runs) {
    const path = join(root, scene.scene, `simd-6t-${prior.repeat}.json`);
    const row = JSON.parse(await readFile(path, "utf8"));
    assert.equal(row.profile, "schutt-1b");
    assert.equal(row.lane, "simd-6t");
    assert.equal(row.fixture, scene.scene);
    assert.equal(row.repeat, prior.repeat);
    assert.match(row.expectedWasmSha256 ?? "", /^[a-f\d]{64}$/i, "missing expected WASM SHA-256");
    assert.equal(row.fixedReplay?.wasmSha256, row.expectedWasmSha256, "fixed replay WASM SHA-256 mismatch");
    assert.equal(row.endReplay?.wasmSha256, row.expectedWasmSha256, "end replay WASM SHA-256 mismatch");
    wasmHashes.add(row.expectedWasmSha256);
    const report = row.schutt;
    fixedHash ??= row.fixedReplay.stateHash;
    if (fixedHash !== row.fixedReplay.stateHash) repeatDifferences.push({ scene: scene.scene, repeat: prior.repeat, check: "fixedHash" });
    const end = row.endReplay.endStep;
    const previousHash = hashesByStep.get(end);
    if (previousHash && previousHash !== row.endReplay.stateHash) {
      repeatDifferences.push({ scene: scene.scene, repeat: prior.repeat, check: "endHash", step: end });
    }
    hashesByStep.set(end, row.endReplay.stateHash);
    if (report.endQuiet && report.quiet.quiet) {
      const current = JSON.stringify(stocks.map(key => report.material.ruhe[key]));
      quietStock ??= current;
      if (current !== quietStock) repeatDifferences.push({ scene: scene.scene, repeat: prior.repeat, check: "quietStock" });
    }
    const samples = host.filter(sample => Date.parse(sample.start) < Date.parse(row.finishedAt)
      && Date.parse(sample.end) > Date.parse(row.begin)).map(sample => sample.backgroundCpuPercent);
    const cpuMeasured = samples.length > 0 && samples.every(value => Number.isFinite(value) && value >= 0);
    const peakBackgroundCpu = cpuMeasured ? Math.max(...samples) : null;
    for (const [source, step, quiet, stock] of [
      [revision.slice(0, 8), prior.endStep, prior.gates.quiet, prior.material.ruhe],
      ["1b", row.endReplay.endStep, report.endQuiet && report.quiet.quiet, report.material.ruhe],
    ]) {
      const amounts = stocks.map(key => stock[key].cells);
      assert.equal(amounts[0], amounts.slice(1).reduce((a, b) => a + b, 0));
      material.push([scene.scene, prior.repeat, source, quiet ? "Ruhe" : "Messende", step, ...amounts]);
    }
    metrics.push({ scene: scene.scene, repeat: prior.repeat, firstRest: report.finalRestStart,
      firstMovement: row.firstMovement, packetAndPlanWait: report.maxWaitSteps, progress: report.progressAudit,
      timing: report.timing, lossesByReason: report.lossesByReason, gates: report.gates,
      backgroundCpu: { samples: samples.length, maxPercent: peakBackgroundCpu,
        above15Percent: cpuMeasured ? peakBackgroundCpu > 15 : null },
      endHash: row.endReplay.stateHash, source: path });
    checkRows.push({ scene: scene.scene, repeat: prior.repeat, source: `${scene.scene}/simd-6t-${prior.repeat}.json`,
      restStep: report.finalRestStart, endStep: row.endReplay.endStep, movement: row.firstMovement,
      timing: report.timing, progress: report.progressAudit, maxWaitSteps: report.maxWaitSteps,
      lossesByReason: report.lossesByReason, gates: report.gates,
      backgroundCpu: cpuMeasured ? peakBackgroundCpu : null, images: report.images ?? [] });
  }
}
assert.equal(metrics.length, 30);
assert.equal(wasmHashes.size, 1, "all 30 RX repeats must use the same WASM build");
const wasmSha256 = wasmHashes.values().next().value;
if (process.argv.includes("--json")) {
  console.log(JSON.stringify({ revision, stocks, material, metrics, repeatDifferences }, null, 2));
} else {
  console.log("| Szene | Lauf | Stand | Zustand | Schritt | Anfang | Fest | Lose | Körper | Pakete | Direkt entfernt | Nicht erzeugt | Verloren |");
  console.log("|---|---:|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|");
  for (const row of material) console.log("| " + row.join(" | ") + " |");
  if (checks) {
    const number = value => Number.isFinite(value)
      ? new Intl.NumberFormat("de-DE", { maximumFractionDigits: 2 }).format(value) : "–";
    const step = value => Number.isSafeInteger(value) ? String(value) : "–";
    const mark = value => value === true ? "✓" : value === false ? "✗" : "–";
    const bound = (value, limit, passed) => `${number(value)}/${number(limit)} ${mark(passed)}`;
    const line = values => "| " + values.join(" | ") + " |";
    const rows = checkRows.map(run => {
      const { timing, progress, gates } = run;
      const kTiming = [
        `Gesamt ${bound(timing?.totalMaxMs, 16.7, gates?.overall)}`,
        `Eigen-p99,9 ${bound(timing?.ownP999Ms, 8, gates?.ownP999)}`,
        `Eigen-max ${bound(timing?.ownMaxMs, 12, gates?.ownMax)}`,
        `60er ${bound(timing?.worstSecondMeanMs, 8, gates?.worstSecond)}`,
        `Bild-p95 ${bound(timing?.frameP95Ms, 16.7, gates?.frames)}`,
      ].join(" · ");
      const phaseRest = Number.isFinite(progress?.residualP999Ms)
        ? `${number(progress.residualP999Ms)} ms` : "–";
      const n8 = Number.isFinite(progress?.discardedShare)
        ? `${number(progress.discardedShare * 100)} %` : "–";
      const age = `Schlaf ${step(progress?.sleepAge)}/300 ${mark(gates?.sleepAge)} · Wartezeit ${step(run.maxWaitSteps)}/300 ${mark(gates?.wait)}`;
      const lossNames = { outsideWorldSide: "Außenrand", belowFloor: "Unter Boden" };
      const losses = run.lossesByReason && Object.entries(run.lossesByReason).length
        ? Object.entries(run.lossesByReason).map(([reason, counts]) =>
          `${lossNames[reason] ?? reason} ${step(counts.events)} Ereignisse/${step(counts.cells)} Zellen`).join(" · ")
        : "–";
      const cpu = Number.isFinite(run.backgroundCpu)
        ? run.backgroundCpu > 15 ? `**${number(run.backgroundCpu)} % · über 15 %**` : `${number(run.backgroundCpu)} %`
        : "–";
      const dir = run.source.slice(0, run.source.lastIndexOf("/"));
      const images = run.images.filter(image => image.file).map(image =>
        `[${image.name ?? image.file}](${encodeURI(`${dir}/${image.file}`)})`).join(", ") || "–";
      return line([
        `[${run.scene} ${run.repeat}](${encodeURI(run.source)})`,
        `${step(run.restStep)} / ${step(run.endStep)}`,
        step(run.movement), kTiming,
        `${phaseRest} (< 1 ms ${mark(gates?.phaseResidual)})`,
        `${n8} (≤ 10 % ${mark(gates?.discardedWork)})`, age, losses, cpu, images,
      ]);
    });
    console.log("\n## RX-Kurzprüfungen\n");
    console.log(`Einheitliche WASM-SHA-256 für alle 30 Wiederholungen: \`${wasmSha256}\`.\n`);
    console.log("| RX-Lauf (Original) | Ruhe / Ende | Bewegung | K-Zeitgrenzen (Messwert/Grenze ms) | Phasenrest p99,9 | N8-Anteil | Alter (Schritte) | Verlustgründe | Fremdlast max. | Bilder |");
    console.log("|---|---:|---:|---|---:|---:|---|---|---:|---|");
    for (const row of rows) console.log(row);
  }
}
