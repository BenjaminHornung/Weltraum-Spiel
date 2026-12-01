import { execFile, execFileSync, spawn } from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
import { appendFile, copyFile, mkdir, open, readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { parseArgs, promisify } from "node:util";

const { values } = parseArgs({ options: {
  exe: { type: "string" }, out: { type: "string" }, cases: { type: "string" },
} });
if (!values.out) throw new Error("Aufruf: node native-abnahme.mjs --out MESSORDNER [--exe sprengplatz.exe] [--cases halle,platte]");
// The paced native mode applies its first edit at step 61. Keep the entire input sequence.
const plan = { halle: 660, platte: 660, turm: 660, "hall-continuous": 660, "hall-empty-commands": 660,
  "hall-impact-pressure": 960, "hall-roof-cuts": 660, "hall-spheres": 60 + 1200 + 600 };
const cases = values.cases?.split(",") ?? Object.keys(plan);
if (new Set(cases).size !== cases.length || cases.some(name => !Object.hasOwn(plan, name))) throw new Error("Unbekannter oder doppelter Fall");
const script = fileURLToPath(import.meta.url);
const git = "C:/Program Files/Git/cmd/git.exe";
const root = execFileSync(git, ["-C", path.dirname(script), "rev-parse", "--show-toplevel"], { encoding: "utf8" }).trim();
const gitRead = (...args) => execFileSync(git, args, { cwd: root, encoding: "utf8" }).trim();
const host = path.join(root, "apps/weltraum-browser/tests/engine-v2/host.ps1");
const summary = path.join(path.dirname(script), "zusammenfassen.mjs");
const lock = path.resolve(gitRead("rev-parse", "--path-format=absolute", "--git-common-dir"), "../.hestia-engine-v2-2.1-measure.lock");
const exe = path.resolve(values.exe ?? path.join(root, "engine/hestia-core/target/release/sprengplatz.exe"));
if (path.basename(exe).toLowerCase() !== "sprengplatz.exe") throw new Error("Die native Messung erwartet sprengplatz.exe");
const pwsh = "C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe";
const hostArgs = ["-NoProfile", "-NonInteractive", "-File", host, "-RunnerPid", String(process.pid)];
const run = path.join(path.resolve(values.out), new Date().toISOString().replaceAll(":", "-") + "-" + randomUUID());
const valid = path.join(run, "host-gueltig");
await mkdir(valid, { recursive: true });
const sha = async file => createHash("sha256").update(await readFile(file)).digest("hex");
const digest = await sha(exe);
const command = promisify(execFile);
const json = (file, value) => writeFile(file, JSON.stringify(value, null, 2) + "\n");
const record = { startedUtc: new Date().toISOString(), command: [process.execPath, ...process.argv.slice(1)],
  commit: gitRead("rev-parse", "HEAD"), status: gitRead("status", "--short"), lock, exe, exeSha256: digest,
  hostPolicy: { requiredPhases: ["before", "during", "after"], foreignCpuLimitPercent: null,
    previousForeignCpuLimitPercent: 15, observedPowerSources: true },
  sources: {}, cases, attempts: [], complete: false };
for (const file of [script, summary, host]) record.sources[path.relative(root, file)] = await sha(file);
const manifest = path.join(run, "messung.json");
await json(manifest, record);
console.log(run);

const monitor = spawn(pwsh, [...hostArgs, "-MainsLock", lock, "-AllowBattery"], { cwd: root, windowsHide: true });
let lockLog = "", lockError = "";
monitor.stdout.on("data", chunk => { lockLog += chunk; });
monitor.stderr.on("data", chunk => { lockError += chunk; });
monitor.on("error", err => { lockError += err.message; });
function checkMonitor() {
  if (monitor.exitCode !== null || monitor.signalCode || lockError) {
    throw new Error(`Messsperre unterbrochen. ${lockError || lockLog}`);
  }
}

function powerSource(power) {
  if (power?.read && power.acLineStatus === 0) return "Akku";
  if (power?.read && power.acLineStatus === 1) return "Netz";
  return "unbekannt";
}

function missingCpuEvidence(samples, requiredPhases) {
  for (const phase of requiredPhases) {
    if (!samples.some(row => row.phase === phase)) return `Keine CPU-Stichprobe für ${phase}`;
  }
  const missing = samples.find(row => !Number.isFinite(row.backgroundCpuPercent) || row.backgroundCpuPercent < 0);
  return missing ? `CPU-Wert fehlt oder ist ungültig in ${missing.phase}` : null;
}

async function attempt(name) {
  const id = `${name}-1`;
  const dir = path.join(run, id);
  await mkdir(dir);
  const trace = path.join(dir, "host.jsonl"), raw = path.join(dir, "roh.json");
  const entry = { id, case: name, command: [exe, name, String(plan[name])], startedUtc: new Date().toISOString(),
    status: "unvollstaendig", hostTrace: path.relative(run, trace) };
  record.attempts.push(entry);
  await json(manifest, record);
  const samples = [];
  let child;
  let exited;
  async function sample(phase) {
    checkMonitor();
    const startedUtc = new Date().toISOString();
    const { stdout } = await command(pwsh, [...hostArgs, "-Admission"], { cwd: root, windowsHide: true, timeout: 20_000 });
    const data = JSON.parse(stdout.replace(/^\uFEFF/, ""));
    if (phase === "during" && (child.exitCode !== null || child.signalCode ||
      !data.processes.some(proc => proc.pid === child.pid && proc.own))) phase = "boundary";
    const row = { ...data, phase, powerSource: powerSource(data.power), startedUtc, finishedUtc: new Date().toISOString() };
    await appendFile(trace, JSON.stringify(row) + "\n");
    samples.push(row);
    checkMonitor();
  }
  try {
    await sample("before");
    if (await sha(exe) !== digest) throw new Error("EXE seit Messbeginn geändert");
    const stdout = await open(raw, "wx"), stderr = await open(path.join(dir, "stderr.txt"), "wx");
    try {
      child = spawn(exe, entry.command.slice(1), { cwd: path.dirname(exe), windowsHide: true,
        stdio: ["ignore", stdout.fd, stderr.fd] });
      exited = new Promise(resolve => {
        child.once("error", error => resolve({ error: error.message }));
        child.once("close", (code, signal) => resolve({ code, signal }));
      });
    } finally { await stdout.close(); await stderr.close(); }
    while (child.pid && child.exitCode === null && !child.signalCode) {
      await sample("during");
      await Promise.race([exited, delay(1500)]);
    }
    entry.exit = await exited;
    await sample("after");
    if (entry.exit.code !== 0) throw new Error(`Nativprogramm fehlgeschlagen: ${JSON.stringify(entry.exit)}`);
    if (await sha(exe) !== digest) throw new Error("EXE während des Messfalls geändert");
    const data = JSON.parse(await readFile(raw, "utf8"));
    if (data.stepTimes.length !== plan[name] || data.stepTimes.some((row, i) =>
      row.step !== i + 1 || !Number.isFinite(row.totalMs) || row.totalMs < 0)) throw new Error("Schrittlücke oder ungültiger Zeitwert");
    const { stdout: result } = await command(process.execPath, [summary, "--native", raw], { cwd: root });
    const [metric] = JSON.parse(result).native;
    if (!metric || metric.case !== name || metric.steps !== plan[name] || metric.editStep !== 61 ||
      metric.timing.checked !== plan[name] || metric.balance.checked !== plan[name] || !metric.timing.worst60) {
      throw new Error("Unvollständige native Schrittberichte");
    }
    entry.timing = metric.timing;
    entry.balance = metric.balance;
    const cpuError = missingCpuEvidence(samples, record.hostPolicy.requiredPhases);
    if (cpuError) {
      entry.status = "hostdaten-unvollstaendig";
      entry.reason = cpuError;
      return;
    }
    entry.status = metric.timing.over25 === 0 && metric.timing.worst60.meanMs <= 8 && metric.balance.errors === 0
      ? "bestanden" : "grenzwert-verfehlt";
    await copyFile(raw, path.join(valid, name + ".json"));
  } finally {
    if (child?.pid && child.exitCode === null && !child.signalCode) { child.kill(); await exited; }
    entry.finishedUtc = new Date().toISOString();
    entry.powerSources = [...new Set(samples.map(row => row.powerSource))];
    entry.hostSamples = samples.map(({ phase, utc, backgroundCpuPercent, powerSource, power }) =>
      ({ phase, utc, backgroundCpuPercent, powerSource, power }));
    try { entry.rawSha256 = await sha(raw); entry.raw = path.relative(run, raw); }
    catch (error) { if (error.code !== "ENOENT") throw error; }
    try { entry.hostSha256 = await sha(trace); } catch (error) { if (error.code !== "ENOENT") throw error; }
    await json(manifest, record);
  }
}

try {
  const waiting = Date.now();
  while (!/^LOCKED\s*$/m.test(lockLog)) {
    checkMonitor();
    if (Date.now() - waiting > 15_000) throw new Error("Keine Bestätigung für die Messsperre");
    await delay(100);
  }
  for (const name of cases) await attempt(name);
  checkMonitor();
  record.complete = cases.every(name => record.attempts.some(entry => entry.case === name && entry.status === "bestanden"));
  if (!record.complete) process.exitCode = 1;
} catch (error) {
  record.error = error.message;
  process.exitCode = 1;
} finally {
  monitor.kill();
  record.finishedUtc = new Date().toISOString();
  await json(manifest, record);
  await writeFile(path.join(run, "messung.sha256"), `${await sha(manifest)}  messung.json\n`);
  if (record.error) console.error(record.error);
}
