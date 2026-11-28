import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { casesInRound, compareMedians, summarizeCases, throttlePairs } from "./summaries.mjs";

const { values } = parseArgs({ options: { tag: { type: "string" }, repeats: { type: "string", default: "3" } } });
const { tag } = values;
assert(/^[a-z0-9][a-z0-9-]*$/.test(tag ?? "") && !["browser", "kern"].includes(tag),
  "Usage: node run.mjs --tag=<new-run-tag> [--repeats=N]");
const repeats = Number(values.repeats);
assert(/^[1-9]\d*$/.test(values.repeats) && Number.isSafeInteger(repeats), "repeats must be a positive integer");
const app = fileURLToPath(new URL("../../", import.meta.url));
const root = path.resolve(app, "../..");
const output = path.join(root, "docs/hestia/engine-v2/phase-2/2.1", tag);
const pwsh = "C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe";
const git = "C:/Program Files/Git/cmd/git.exe";
const host = fileURLToPath(new URL("host.ps1", import.meta.url));
const gitRead = (...args) => execFileSync(git, args, { cwd: root, encoding: "utf8", windowsHide: true }).trim();
const commonGitDir = gitRead("rev-parse", "--path-format=absolute", "--git-common-dir");
const lockFile = path.resolve(commonGitDir, "../.hestia-engine-v2-2.1-measure.lock");
const hostArgs = ["-NoProfile", "-NonInteractive", "-File", host, "-RunnerPid", String(process.pid)];
const cli = path.join(app, "node_modules/@playwright/test/cli.js");
const sha256 = async file => createHash("sha256").update(await readFile(file)).digest("hex");
const delay = ms => new Promise(resolve => setTimeout(resolve, ms));
const record = { tag, repeats, startedUtc: new Date().toISOString(), commit: gitRead("rev-parse", "HEAD"),
  status: gitRead("status", "--short"), node: process.version, wasm: {}, cases: [], throttlePairs: [] };

for (const variant of ["scalar", "simd"]) {
  record.wasm[variant] = {};
  for (const name of ["hestia_core.js", "hestia_core_bg.wasm"]) {
    const relative = path.join("engine-v2", variant, name);
    const digest = await sha256(path.join(app, "dist", relative));
    assert.equal(digest, await sha256(path.join(app, "public", relative)), `Rebuild before measuring: ${relative}`);
    record.wasm[variant][name] = digest;
  }
}
const assetDirectory = path.join(app, "dist/assets");
record.browserAssets = Object.fromEntries(await Promise.all(
  (await readdir(assetDirectory)).filter(name => /^(engine-v2-|simulation\.worker-)/.test(name) && !name.endsWith(".map"))
    .map(async name => [name, await sha256(path.join(assetDirectory, name))]),
));

const monitor = spawn(pwsh, [...hostArgs, "-MainsLock", lockFile], { cwd: app, windowsHide: true });
let monitorError;
let monitorLog = "";
const mainsReady = new Promise((resolve, reject) => {
  monitor.stdout.on("data", chunk => {
    monitorLog += chunk;
    monitorError = monitorLog.match(/^OFF\s*$/m) ? new Error("AC power lost or unknown") : undefined;
    if (monitorError) reject(monitorError);
    else if (/^AC\s*$/m.test(monitorLog)) resolve();
  });
  monitor.on("error", error => { monitorError = error; reject(error); });
  monitor.on("exit", code => {
    monitorError ??= new Error(`Power/lock monitor stopped (exit ${code}). Check mains and the measurement lock.`);
    reject(monitorError);
  });
});
let monitorStderr = "";
monitor.stderr.on("data", chunk => { monitorStderr += chunk; });

function execChild(executable, args, options = {}) {
  const child = spawn(executable, args, { cwd: app, windowsHide: true, ...options });
  let stdout = "", stderr = "";
  child.stdout?.on("data", chunk => { stdout += chunk; });
  child.stderr?.on("data", chunk => { stderr += chunk; });
  const result = new Promise(resolve => {
    child.on("error", error => resolve({ error, stdout, stderr }));
    child.on("close", (code, signal) => resolve({ code, signal, stdout, stderr }));
  });
  return { child, result };
}

async function hostSample(phase) {
  const result = await execChild(pwsh, hostArgs).result;
  if (result.error || result.code !== 0) throw new Error(`Host sample ${phase} failed: ${result.error ?? result.stderr}`);
  return { phase, ...JSON.parse(result.stdout) };
}

function verifyHost(sample) {
  if (monitorError) throw monitorError;
  assert(sample.power.read && sample.power.acLineStatus === 1, `AC power missing: ${sample.phase}`);
  const outsiders = sample.processes.filter(proc => !proc.own && ["chrome", "benchmark"].includes(proc.kind));
  assert(outsiders.length === 0, `Concurrent Chrome/Playwright/benchmark: ${JSON.stringify(outsiders)}`);
}

function percentile(values, fraction) {
  if (!values.length) return null;
  const sorted = values.toSorted((a, b) => a - b);
  return sorted[Math.ceil(sorted.length * fraction) - 1];
}

function evaluate({ kind, measurements, stationaryRefreshMs, changedPixels }) {
  const edit = measurements.steps.find(step => step.edits.includes(kind));
  const steps = measurements.steps.filter(({ report }) => report.step >= edit.report.step && report.step < edit.report.step + 180);
  assert.equal(steps.length, 180);
  assert(steps.every(({ report }, index) => report.step === edit.report.step + index && Number.isFinite(report.totalMs)));
  const values = steps.map(({ report }) => report.totalMs);
  let worst;
  for (let start = 0; start + 60 <= values.length; start++) {
    const window = values.slice(start, start + 60);
    const meanMs = window.reduce((sum, time) => sum + time, 0) / window.length;
    if (!worst || meanMs > worst.meanMs) worst = { firstStep: steps[start].report.step, meanMs,
      above16_7: window.filter(value => value > 16.7).length, longestMs: Math.max(...window) };
  }
  const frames = measurements.frames.filter(frame => frame.submittedAt >= edit.endedAt &&
    frame.submittedAt <= steps.at(-1).endedAt);
  const editFrame = measurements.frames.find(frame => frame.editSteps.includes(edit.report.step));
  const allShown = frames.flatMap(frame => frame.shown);
  const gpu = frames.flatMap(frame => frame.gpu ? [frame.gpu] : []);
  const refreshMedian = percentile(stationaryRefreshMs, 0.5);
  return {
    kind, changedPixels, adapter: measurements.adapter, steps: steps.length, worst60: worst,
    meanMs: values.reduce((sum, value) => sum + value, 0) / values.length,
    above16_7: values.filter(value => value > 16.7).length, longestMs: Math.max(...values),
    movingBodiesPeak: Math.max(...steps.map(step => step.report.movingBodies)),
    observedStepsPerSecond: 1000 * (steps.length - 1) / (steps.at(-1).startedAt - steps[0].startedAt),
    idleRafHz: refreshMedian ? 1000 / refreshMedian : null,
    cpuFrameIntervalP50Ms: percentile(frames.flatMap(f => f.cpuIntervalMs === null ? [] : [f.cpuIntervalMs]), 0.5),
    gpuFrameP95Ms: percentile(gpu.map(frame => frame.frameMs), 0.95),
    gpuRasterP95Ms: percentile(gpu.map(frame => frame.rasterMs), 0.95),
    gpuLightP95Ms: percentile(gpu.map(frame => frame.halfLightMs), 0.95),
    gpuComposeP95Ms: percentile(gpu.map(frame => frame.composeMs), 0.95),
    editStepToImage: editFrame.shown.find(sample => sample.step === edit.report.step),
    shownSteps: { count: allShown.length, submitP95Ms: percentile(allShown.map(step => step.toSubmitMs), 0.95),
      doneP95Ms: percentile(allShown.flatMap(step => step.toDoneMs === undefined ? [] : [step.toDoneMs]), 0.95) },
  };
}

async function stopTestTree(child) {
  // The test, Chromium and Vite form an owned process tree. Kill only that tree on an invalid run.
  if (!child.pid || child.exitCode !== null || child.signalCode !== null) return;
  await execChild(path.join(process.env.SystemRoot, "System32/taskkill.exe"), ["/PID", String(child.pid), "/T", "/F"]).result;
}

async function runCase({ label, simd, shape, fps }, repeat, position) {
  const relativeDir = path.join(`repeat-${String(repeat).padStart(2, "0")}`, label);
  const directory = path.join(output, relativeDir);
  const item = { label, simd, shape, fps, repeat, position, host: [] };
  record.cases.push(item);
  const sample = async phase => {
    const measurement = await hostSample(phase);
    item.host.push(measurement);
    verifyHost(measurement);
  };
  await sample("before");
  await mkdir(directory, { recursive: true });
  const { child, result } = execChild(process.execPath, [cli, "test", "--config", "playwright.engine-v2.config.ts"], {
    env: { ...process.env, PLAYWRIGHT_BROWSERS_PATH: "C:/IFI_SourceCode/Utils/ms-playwright",
      HESTIA_V2_SERIES: "1", HESTIA_V2_SIMD: String(simd), HESTIA_V2_SHAPE: shape, HESTIA_V2_FPS: fps,
      HESTIA_V2_CASE_DIR: directory },
    stdio: "inherit",
  });
  let active = true;
  let testResult;
  const monitorCase = result.then(() => { active = false; });
  try {
    while (active) {
      if (monitorError) throw monitorError;
      await sample("during");
      const nextSample = Date.now() + 1500;
      while (active && Date.now() < nextSample) {
        if (monitorError) throw monitorError;
        await Promise.race([monitorCase, delay(250)]);
      }
    }
    testResult = await result;
    if (testResult.error) throw testResult.error;
  } finally {
    await stopTestTree(child);
    await sample("after");
  }
  const folders = await readdir(directory, { withFileTypes: true }).catch(error => {
    if (error.code === "ENOENT" && testResult.code !== 0) return [];
    throw error;
  });
  const files = await Promise.all(folders.filter(folder => folder.isDirectory())
    .map(async folder => ({ name: folder.name, files: await readdir(path.join(directory, folder.name)) })));
  const adapterEvidence = files.find(folder => folder.files.includes("adapter.json"));
  if (adapterEvidence) {
    item.adapters = JSON.parse(await readFile(path.join(directory, adapterEvidence.name, "adapter.json"), "utf8"));
  }
  assert.equal(testResult.code, 0, `Playwright failed for repeat ${repeat}, ${label}: ${testResult.signal ?? testResult.code}`);
  const raw = files.find(folder => folder.files.includes("browser.json"));
  assert(raw, `Missing browser.json for ${label}`);
  item.browserPath = path.join(relativeDir, raw.name, "browser.json");
  const browser = JSON.parse(await readFile(path.join(output, item.browserPath), "utf8"));
  item.browserVersion = browser.browser;
  item.results = browser.runs.map(evaluate);
}

let opened = false;
let timeout;
try {
  await Promise.race([mainsReady, new Promise((_, reject) => {
    timeout = setTimeout(() => reject(new Error("Power/lock monitor did not start")), 15_000);
  })]);
  clearTimeout(timeout);
  await mkdir(output);
  opened = true;
  for (let repeat = 1; repeat <= repeats; repeat++) {
    for (const [index, variant] of casesInRound(repeat).entries()) {
      try {
        await runCase(variant, repeat, index + 1);
      } finally {
        await writeFile(path.join(output, "raw.json"), JSON.stringify(record, null, 2));
      }
    }
    const round = record.cases.filter(item => item.repeat === repeat);
    record.throttlePairs.push(...throttlePairs(round).map(pair => ({ repeat, ...pair })));
  }
  if (monitorError) throw monitorError;
  record.summaries = summarizeCases(record.cases, repeats);
  record.differences = compareMedians(record.summaries);
  record.finishedUtc = new Date().toISOString();
} catch (error) {
  record.invalid = error.message;
  console.error(record.invalid);
  if (monitorStderr) console.error(monitorStderr.trim());
  process.exitCode = 1;
} finally {
  clearTimeout(timeout);
  monitor.kill();
  if (opened) await writeFile(path.join(output, "raw.json"), JSON.stringify(record, null, 2));
}
