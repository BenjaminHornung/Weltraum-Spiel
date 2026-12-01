import { createHash } from "node:crypto";
import { readFile, readdir, stat, writeFile } from "node:fs/promises";
import path from "node:path";
import { parseArgs } from "node:util";

const { values } = parseArgs({ options: {
  browser: { type: "string" }, native: { type: "string" }, out: { type: "string" },
} });
if (!values.browser && !values.native) {
  throw new Error("Aufruf: node zusammenfassen.mjs --browser BILDORDNER --native NATIVORDNER [--out NEUE_DATEI.json]");
}
const base = values.out ? path.dirname(path.resolve(values.out)) : process.cwd();
const relative = file => path.relative(base, file).split(path.sep).join("/");
const hash = bytes => createHash("sha256").update(bytes).digest("hex");
const expectedBrowser = ["referenzhalle", "referenzturm", "referenzhaus", "referenzbruecke", "referenzbogen",
  "referenzueberhang", "hohlturm", "hanghaus", "felsueberhang", "felsbruecke", "turm"];
const expectedNative = ["halle", "platte", "turm", "hall-continuous", "hall-empty-commands", "hall-impact-pressure",
  "hall-roof-cuts", "hall-spheres"];
const nativeInputs = {
  halle: "Halleneingriff", platte: "Platteneingriff", turm: "Turmeingriff",
  "hall-continuous": "Halleneingriff, danach bis zu 240 Bodenschnitte",
  "hall-empty-commands": "Halleneingriff, danach bis zu 240 Schnitte an leeren Zellen",
  "hall-impact-pressure": "Halleneingriff, danach Bodenschnitte ab relativem Schritt 80",
  "hall-roof-cuts": "Bis zu 600 Schritte mit je einem Dachschnitt",
  "hall-spheres": "Bis zu 1.200 Schritte mit einer Kugel alle zehn Schritte",
};

async function* files(input, accepts) {
  if ((await stat(input)).isFile()) {
    if (accepts(path.basename(input))) yield input;
    return;
  }
  const entries = await readdir(input, { withFileTypes: true });
  for (const entry of entries.sort((a, b) => a.name.localeCompare(b.name, "en"))) {
    const file = path.join(input, entry.name);
    if (entry.isDirectory()) yield* files(file, accepts);
    else if (entry.isFile() && accepts(entry.name)) yield file;
  }
}

function decode(bytes) {
  const encoding = bytes[0] === 255 && bytes[1] === 254 ? "utf16le" : "utf8";
  return bytes.toString(encoding).replace(/^\uFEFF/, "").trim();
}

function summarizeSteps(steps) {
  const cellKeys = ["terrainCells", "bodyCells", "particleCells", "directRemovedCellsTotal", "unspawnedCells"];
  const massKeys = ["terrainMassKg", "bodyMassKg", "particleMassKg", "directRemovedMassKg", "unspawnedMassKg"];
  const balance = { checked: 0, errors: 0, firstErrorStep: null };
  let peak = null, over25 = 0, timed = 0, worst60 = null, rollingSum = 0;
  let firstBody = null, firstMovement = null, firstReturn = null, firstImpactDamage = null;
  const window = [];
  let previousStep;
  for (const row of steps) {
    if (row.step !== previousStep + 1 || !Number.isFinite(row.totalMs)) {
      window.length = 0;
      rollingSum = 0;
    }
    previousStep = row.step;
    if (Number.isFinite(row.totalMs)) {
      timed++;
      if (!peak || row.totalMs > peak.ms) peak = { step: row.step, ms: row.totalMs };
      if (row.totalMs > 25) over25++;
      window.push(row.totalMs);
      rollingSum += row.totalMs;
      if (window.length > 60) rollingSum -= window.shift();
      if (window.length === 60 && (!worst60 || rollingSum / 60 > worst60.meanMs)) {
        worst60 = { firstStep: row.step - 59, lastStep: row.step, meanMs: rollingSum / 60 };
      }
    }
    if (row.bodyCount > 0) firstBody ??= row.step;
    if (row.movingBodies > 0) firstMovement ??= row.step;
    if (row.returnedBodies > 0) firstReturn ??= row.step;
    if (row.impactBodyFragments > 0 || row.impactBodyCells > 0 || row.impactTerrainCells > 0) firstImpactDamage ??= row.step;
    if (!["initialCells", "initialMassKg", ...cellKeys, ...massKeys].every(key => Number.isFinite(row[key]))) continue;
    balance.checked++;
    if (cellKeys.reduce((sum, key) => sum + row[key], 0) !== row.initialCells ||
        massKeys.reduce((sum, key) => sum + row[key], 0) !== row.initialMassKg) {
      balance.errors++;
      balance.firstErrorStep ??= row.step;
    }
  }
  return { steps: steps.length, firstBody, firstMovement, firstReturn, firstImpactDamage,
    timing: { checked: timed, peak, over25: timed ? over25 : null, worst60 },
    balance: { ...balance, errors: balance.checked ? balance.errors : null, missing: steps.length - balance.checked } };
}

async function frameInfo(folder, frame) {
  if (typeof frame.file !== "string" || path.basename(frame.file) !== frame.file || !frame.file.endsWith(".png")) {
    throw new Error(`Ungültiger Bildname in ${folder}`);
  }
  const file = path.join(folder, frame.file);
  let actual = null;
  try { actual = hash(await readFile(file)); }
  catch (error) { if (error.code !== "ENOENT") throw error; }
  return { path: relative(file), step: frame.step, completedFrame: frame.completedFrameBeforeCapture ?? null,
    recordedSha256: frame.sha256 ?? null, sha256: actual,
    matches: actual && frame.sha256 ? actual === frame.sha256 : null };
}

const result = { browser: [], native: [], missingBrowser: [], missingNative: [] };
if (values.browser) {
  for await (const file of files(values.browser, name => name === "bildfolge.json")) {
    const bytes = await readFile(file);
    const item = JSON.parse(decode(bytes));
    const frames = [];
    for (const frame of item.frames ?? []) frames.push(await frameInfo(path.dirname(file), frame));
    const actions = item.actions ?? [];
    result.browser.push({ case: item.building, raw: relative(file), rawSha256: hash(bytes),
      wasmSha256: item.wasmSha256 ?? null, actions, trigger: actions.find(action => action.step === item.triggerStep) ?? null,
      recordedMovementStep: item.movementStep ?? null, frames,
      ...summarizeSteps((item.steps ?? []).map(step => step.report)) });
  }
}
if (values.native) {
  for await (const file of files(values.native, name => /\.(?:json|jsonl|ndjson)$/i.test(name))) {
    const bytes = await readFile(file);
    const source = decode(bytes);
    let rows;
    try { rows = JSON.parse(source); }
    catch { rows = source.split(/\r?\n/).filter(Boolean).map(line => JSON.parse(line)); }
    for (const [index, item] of (Array.isArray(rows) ? rows : [rows]).entries()) {
      if (!item || typeof item.case !== "string" || !Array.isArray(item.stepTimes)) continue;
      result.native.push({ case: item.case, raw: relative(file), rawRecord: index + 1, rawSha256: hash(bytes),
        seed: item.seed ?? null, configuredInput: nativeInputs[item.case] ?? null, editStep: item.editStep ?? null,
        activeLimit: item.activeLimit ?? null, reportedStepsOverWorkBudget: item.stepsOverWorkBudget ?? null,
        workBudgetMs: item.workBudgetMs ?? null, stateHash: item.stateHash ?? null,
        reportedBalanceErrors: item.balanceErrorSteps ?? null, ...summarizeSteps(item.stepTimes) });
    }
  }
}
result.missingBrowser = expectedBrowser.filter(name => !result.browser.some(item => item.case === name));
result.missingNative = expectedNative.filter(name => !result.native.some(item => item.case === name));
result.notes = ["null = Wert fehlt oder Ereignis im Rohdatenausschnitt nicht beobachtet.",
  "worst60 = höchster gleitender Mittelwert von 60 aufeinanderfolgenden Simulationsschritten.",
  "Bildläufe verwenden die Einzelschrittuhr. Die Schrittzeiten allein belegen keine Abnahme bei zulässiger Fremdlast.",
  "Dateipfade sind relativ zur Ausgabedatei, bei Ausgabe auf stdout relativ zum Arbeitsverzeichnis."];
const json = JSON.stringify(result, null, 2) + "\n";
if (values.out) await writeFile(values.out, json, { flag: "wx" });
else process.stdout.write(json);
