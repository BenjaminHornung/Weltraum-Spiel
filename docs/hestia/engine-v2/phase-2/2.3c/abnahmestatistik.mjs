import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { parseArgs } from "node:util";

const { values } = parseArgs({ options: {
  main: { type: "string" }, half: { type: "string" }, out: { type: "string" },
  format: { type: "string", default: "md" },
} });
assert(values.main || values.half, "Specify --main <raw.json> and/or --half <raw.json>");
assert(["md", "csv", "errors", "hashes"].includes(values.format), "Unknown output format");
const rows = [], failures = [], hashes = [], series = [];
const digest = buffer => createHash("sha256").update(buffer).digest("hex");
const key = (label, repeat) => label + "/" + repeat;
const average = values => values.reduce((a, b) => a + b, 0) / values.length;
const na = "n/a";

function metrics(run, result) {
  const steps = run.measurements.steps.filter(s => s.report.step >= run.firstStep && s.report.step < run.firstStep + run.stepCount);
  assert.equal(steps.length, run.stepCount);
  assert(steps.length >= 60 && steps.every((s, i) => s.report.step === run.firstStep + i && Number.isFinite(s.report.totalMs)));
  const times = steps.map(s => s.report.totalMs);
  const peak = Math.max(...times);
  const maxStep = steps[times.indexOf(peak)].report.step;
  const above = limit => times.filter(time => time > limit).length;
  let worst = { mean: -1 };
  for (let i = 0; i + 60 <= times.length; i++) {
    const window = times.slice(i, i + 60);
    const mean = average(window);
    if (mean > worst.mean) worst = { mean, first: steps[i].report.step, max: Math.max(...window),
      above16: window.filter(v => v > 16.7).length, above25: window.filter(v => v > 25).length };
  }
  const seconds = run.measurements.timeScale.filter(s => s.startAt >= steps[0].startedAt && s.startAt + 1000 <= steps.at(-1).endedAt);
  const minScale = seconds.length ? Math.min(...seconds.map(s => s.factor)) : null;
  const edit = steps.find(s => s.edits.length);
  const response = edit ? steps.filter(s => s.report.step >= edit.report.step) : [];
  const body = response.find(s => s.changes.createdBodies > 0);
  const moving = response.find(s => s.report.movingBodies > 0);
  const stepsFromEdit = target => target ? target.report.step - edit.report.step : null;
  const wallFromEdit = target => target ? target.endedAt - edit.startedAt : null;
  const missing = !edit || run.kind === "haus-wandloch" ? na : "nicht beobachtet";
  assert.deepEqual([peak, above(16.7), above(25), worst.first, worst.mean, worst.above16, worst.above25, minScale],
    [result.longestMs, result.above16_7, result.above25, result.worst60.firstStep, result.worst60.meanMs,
      result.worst60.above16_7, result.worst60.above25, result.timeScaleMin]);
  assert.deepEqual([edit?.report.step ?? null, stepsFromEdit(body), stepsFromEdit(moving)],
    [result.editResponse?.step ?? null, result.editResponse?.stepsToFirstBody ?? null, result.editResponse?.stepsToFirstMovement ?? null]);
  return { Schritte: times.length, Ueber16_7: above(16.7), Ueber25: above(25), Maximum_ms: peak, Max_Schritt: maxStep,
    Fenster_von: worst.first, Fenster_bis: worst.first + 59, Fenster_Mittel_ms: worst.mean, Fenster_Max_ms: worst.max,
    Fenster_Ueber16_7: worst.above16, Fenster_Ueber25: worst.above25, Zeitlupe_min: minScale ?? na,
    Edit_Schritt: edit?.report.step ?? na, Koerper_Schritte: stepsFromEdit(body) ?? missing, Bewegung_Schritte: stepsFromEdit(moving) ?? missing,
    Koerper_Wandzeit_ms: wallFromEdit(body) ?? missing, Bewegung_Wandzeit_ms: wallFromEdit(moving) ?? missing };
}

for (const [label, rawPath, planned] of [["Hauptreihe", values.main, 64], ["Halbtakt", values.half, 4]]) {
  if (!rawPath) continue;
  const rawBytes = await readFile(rawPath);
  const raw = JSON.parse(rawBytes);
  const directory = path.dirname(path.resolve(rawPath));
  const keys = new Set(raw.plan.map(p => key(p.variant.label, p.repeat)));
  assert.equal(raw.plan.length, planned);
  assert.equal(keys.size, planned, "Plan includes duplicate runs");
  assert.equal(raw.hostPolicy.backgroundCpu, "report-only", "Expected raw data from the new host policy");
  const accepted = new Set();
  const addHash = (group, file, sha) => {
    assert.match(sha, /^[0-9a-f]{64}$/i);
    hashes.push({ Reihe: label, Tag: raw.tag, Gruppe: group, Datei: file, SHA256: sha });
  };
  addHash("Serie", path.basename(rawPath), digest(rawBytes));
  for (const [variant, files] of Object.entries(raw.wasm)) {
    for (const [file, sha] of Object.entries(files)) addHash("WASM / " + variant, file, sha);
  }
  for (const [file, sha] of Object.entries(raw.browserAssets)) addHash("Browserbuild", file, sha);
  for (const [file, sha] of Object.entries(raw.measurementFiles)) addHash("Messquellcode", file, sha);
  for (const item of raw.cases) {
    const id = key(item.label, item.repeat);
    assert(keys.has(id));
    const identity = { Reihe: label, Tag: raw.tag, Fall: item.label, Runde: item.repeat, Versuch: item.attempt };
    if (item.invalid) {
      const current = item === raw.cases.at(-1) && item.invalid === "Attempt interrupted" && !raw.invalid && !raw.finishedUtc;
      failures.push({ ...identity, Status: current ? "laufend oder unterbrochen" : "ungültig", Grund: item.invalid, Verzeichnis: item.directory ?? na });
      continue;
    }
    assert(item.result && !accepted.has(id), "Missing result or duplicate accepted run " + id);
    accepted.add(id);
    const bytes = await readFile(path.resolve(directory, item.browserPath));
    addHash("Browserrohdaten", item.browserPath, digest(bytes));
    const browser = JSON.parse(bytes);
    assert.equal(browser.runs.length, 1);
    const run = browser.runs[0];
    assert.equal(run.kind, item.kind);
    const m = metrics(run, item.result);
    const adc = run.measurements.adapter;
    assert.equal(adc.device.toLowerCase(), item.dxgi.Device.toLowerCase());
    assert.equal(adc.isFallbackAdapter, false);
    const readings = phase => item.host.filter(s => s.phase === phase).map(s => s.backgroundCpuPercent);
    const before = readings("before"), during = readings("during"), after = readings("after");
    for (const samples of [before, during, after]) assert(samples.length && samples.every(s => Number.isFinite(s) && s >= 0));
    const cpu = item.backgroundCpu;
    assert.deepEqual([before.at(-1), average(during), Math.max(...during), after.at(-1)],
      [cpu.beforePercent, cpu.meanPercent, cpu.maxPercent, cpu.afterPercent]);
    const proof = browser.workerCpu;
    if (label === "Halbtakt") {
      assert.equal(proof?.rate, 2);
      assert.equal(proof?.verified, true);
      for (const ratio of [proof.startRatio, proof.endRatio]) assert(ratio >= 1.8 && ratio <= 2.2);
    }
    rows.push({ ...identity, ...m, CPU_vor_pct: before.at(-1), CPU_waehrend_Mittel_pct: average(during),
      CPU_waehrend_Max_pct: Math.max(...during), CPU_nach_pct: after.at(-1), CPU_Stichproben_waehrend: during.length,
      Adapter: adc.description, Geraete_ID: adc.device, LUID: item.dxgi.Luid, Worker_Faktor_vor: proof?.startRatio ?? na,
      Worker_Faktor_nach: proof?.endRatio ?? na, Rohdatei: item.browserPath, Commit: raw.commit });
  }
  if (raw.finishedUtc) assert.equal(accepted.size, planned, "Finished marker on incomplete series");
  series.push({ label, tag: raw.tag, commit: raw.commit, planned, count: accepted.size, state: raw.finishedUtc ? "beendet" : raw.invalid ? "abgebrochen" : "Zwischenstand" });
  if (raw.invalid) failures.push({ Reihe: label, Tag: raw.tag, Fall: "Gesamtreihe", Runde: na, Versuch: na,
    Status: "abgebrochen", Grund: raw.invalid, Verzeichnis: "." });
}

const csv = (items, fallback) => {
  const fields = Object.keys(items[0] ?? fallback);
  const quote = value => '"' + String(value ?? na).replaceAll('"', '""') + '"';
  return [fields, ...items.map(item => fields.map(f => item[f]))].map(row => row.map(quote).join(",")).join("\r\n") + "\r\n";
};
const cell = value => String(value ?? na).replaceAll("|", "\\|").replaceAll("\n", " ");
const fmt = value => typeof value === "number" ? value.toLocaleString("de-DE", { maximumFractionDigits: 3, useGrouping: false }) : value;
const table = (labels, data) => ["| " + labels.join(" | ") + " |", "| " + labels.map(() => "---").join(" | ") + " |",
  ...data.map(row => "| " + row.map(v => cell(fmt(v))).join(" | ") + " |")].join("\n");
const parts = ["# Browser-Abnahme 2.3c",
  "Ein gültiger Lauf erfüllt die Messbedingungen. Die Schrittzeiten und die Zeitlupe sind die gemessenen Ergebnisse. Das 60er-Fenster umfasst 60 aufeinanderfolgende Simulationsschritte mit der höchsten mittleren Schrittzeit. Die Zeitlupe verwendet vollständige Echtzeitsekunden im Beobachtungsfenster.",
  "Die Reaktion zählt ab dem ersten Eingriff. Der Eingriffsschritt hat den Abstand 0. Die Wandzeit reicht vom Beginn des Eingriffsschritts bis zum Ende des ersten Schritts mit Körper oder Bewegung. Für unberührte Szenen und das Wandloch ist eine ausbleibende Reaktion vorgesehen. Die CSV enthält die ungerundeten Werte."];
for (const s of series) {
  parts.push("## " + s.label, `${s.count} von ${s.planned} gültig. ${s.state}. Serienkennung \`${s.tag}\`. Commit \`${s.commit}\`.`);
  const set = rows.filter(r => r.Reihe === s.label);
  if (!set.length) continue;
  parts.push(table(["Fall", "Runde", "Versuch", "Schritte", ">16,7 ms", ">25 ms", "Max. ms", "Max. Schritt", "Fenster von–bis", "Fenster Ø ms", "Min. Zeitlupe", "Körper / Bewegung (Schritte)"],
    set.map(r => [r.Fall, r.Runde, r.Versuch, r.Schritte, r.Ueber16_7, r.Ueber25, r.Maximum_ms, r.Max_Schritt,
      r.Fenster_von + "–" + r.Fenster_bis, r.Fenster_Mittel_ms, r.Zeitlupe_min, r.Koerper_Schritte + " / " + r.Bewegung_Schritte])));
  parts.push(table(["Fall", "Runde", "Adapter", "Last vorher %", "Last während Ø %", "Last während max. %", "Last nachher %", "Stichproben während", "Worker-Faktor vor / nach"],
    set.map(r => [r.Fall, r.Runde, r.Adapter, r.CPU_vor_pct, r.CPU_waehrend_Mittel_pct, r.CPU_waehrend_Max_pct, r.CPU_nach_pct,
      r.CPU_Stichproben_waehrend, fmt(r.Worker_Faktor_vor) + " / " + fmt(r.Worker_Faktor_nach)])));
}
parts.push("## Fehlversuche und offene Versuche", failures.length ? table(["Reihe", "Fall", "Runde", "Versuch", "Status", "Grund", "Pfad"],
  failures.map(r => [r.Reihe, r.Fall, r.Runde, r.Versuch, r.Status, r.Grund, r.Verzeichnis])) : "Keine Fehlversuche.");
parts.push("## Prüfsummen", table(["Reihe", "Gruppe", "Datei", "SHA-256"], hashes.map(r => [r.Reihe, r.Gruppe, r.Datei, r.SHA256])));
const outputs = { md: ["bericht.md", parts.join("\n\n") + "\n"], csv: ["laeufe.csv", csv(rows, { Reihe: 0, Tag: 0, Fall: 0, Runde: 0, Versuch: 0 })],
  errors: ["fehlversuche.csv", csv(failures, { Reihe: 0, Tag: 0, Fall: 0, Runde: 0, Versuch: 0, Status: 0, Grund: 0, Verzeichnis: 0 })],
  hashes: ["pruefsummen.csv", csv(hashes)] };
if (values.out) {
  await mkdir(values.out, { recursive: true });
  for (const [name, content] of Object.values(outputs)) await writeFile(path.join(values.out, name), content, { flag: "wx" });
} else process.stdout.write(outputs[values.format][1]);
