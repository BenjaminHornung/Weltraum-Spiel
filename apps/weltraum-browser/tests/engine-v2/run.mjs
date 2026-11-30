import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { casesInRound, compareMedians, defaultGpuLoad, gpuLoadCases, summarizeCases, throttlePairs } from "./summaries.mjs";

const { values } = parseArgs({ options: {
  tag: { type: "string" }, repeats: { type: "string", default: "3" }, suite: { type: "string" }, case: { type: "string" },
  "rtx-load": { type: "string" }, "arc-load": { type: "string" },
  "queue-limit": { type: "string" },
} });
const { suite } = values;
assert(!values.case || suite, "--case requires a suite");
assert(!suite || ["light", "budget", "light-parity", "startup", "present", "gpu-calibrate", "gpu-load", "gpu-visual", "lagune"].includes(suite),
  "Unknown measurement suite");
const queueLimit = values["queue-limit"] === undefined ? undefined : Number(values["queue-limit"]);
assert(queueLimit === undefined || queueLimit === 1 || queueLimit === 2, "Specify --queue-limit=1 or 2");

function configuredGpuLoad(gpu) {
  const load = Number(values[`${gpu}-load`] ?? defaultGpuLoad[gpu]);
  assert(Number.isInteger(load) && load > 0 && load <= 32768, `Specify --${gpu}-load=1..32768`);
  return load;
}

function measurementCases(repeat) {
  if (suite === "lagune") {
    const adapters = repeat % 2 ? ["rtx", "arc"] : ["arc", "rtx"];
    return adapters.flatMap(gpu => {
      const base = { kind: "lagune", gpu, simd: 1, fps: "", present: "default" };
      return [
        { ...base, label: `${gpu}-lagune`, steps: 300 },
        { ...base, label: `${gpu}-lagune-sichtbar`, steps: 120, captureLagoon: true },
      ];
    });
  }
  if (!suite) return casesInRound(repeat).map(variant => variant.gpuLoad
    ? { ...variant, gpuLoad: configuredGpuLoad(variant.gpu), queueLimit: queueLimit ?? variant.queueLimit } : variant);
  const profiles = ["full", "no-bodies", "no-terrain", "no-dirty-history", "no-rays-or-dirty-history"];
  return ["rtx", "arc"].flatMap(gpu => {
    const base = { gpu, simd: 1, kind: "haufen", count: 200, fps: "", present: "standard" };
    if (suite === "light") {
      return profiles.map((_, index) => {
        const profile = profiles[(index + repeat - 1) % profiles.length];
        return { ...base, label: `${gpu}-${profile}`, lightProfile: profile };
      });
    }
    if (suite === "budget") return [{ ...base, label: `${gpu}-full` }];
    if (suite === "light-parity") return [{ ...base, label: `${gpu}-light-parity`, steps: 600 }];
    if (suite === "startup") {
      return [{ ...base, label: `${gpu}-startup-voxels`, trace: true, steps: 120 }];
    }
    if (suite === "present") return ["haufen", "grenade"].map(kind => ({
      ...base, kind, count: kind === "haufen" ? base.count : undefined,
      label: `${gpu}-${kind}-cached`, fps: "20", present: "default",
    }));
    const loaded = gpuLoadCases(gpu, configuredGpuLoad(gpu), queueLimit);
    return suite === "gpu-load" ? loaded : [{ ...loaded[0], steps: 240 }];
  });
}
const { tag } = values;
assert(/^[a-z0-9][a-z0-9-]*$/.test(tag ?? "") && !["browser", "kern"].includes(tag),
  "Usage: node run.mjs --tag=<new-run-tag> [--repeats=N]");
const repeats = Number(values.repeats);
assert(/^[1-9]\d*$/.test(values.repeats) && Number.isSafeInteger(repeats), "repeats must be a positive integer");
const app = fileURLToPath(new URL("../../", import.meta.url));
const root = path.resolve(app, "../..");
const reportRoot = suite === "lagune" ? "phase-3/3.1" : "phase-2/2.3b";
const output = path.join(root, "docs/hestia/engine-v2", reportRoot, tag);
const pwsh = "C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe";
const git = "C:/Program Files/Git/cmd/git.exe";
const host = fileURLToPath(new URL("host.ps1", import.meta.url));
const dxgiProbe = path.join(root, "spikes/engine-v2-v3b-licht/adapter-luids.ps1");
const deviceIds = { rtx: "0x2db9", arc: "0x7d51" };
const gitRead = (...args) => execFileSync(git, args, { cwd: root, encoding: "utf8", windowsHide: true }).trim();
const commonGitDir = gitRead("rev-parse", "--path-format=absolute", "--git-common-dir");
// Use the 2.1 lock too, so both versions exclude each other.
const lockFile = path.resolve(commonGitDir, "../.hestia-engine-v2-2.1-measure.lock");
const hostArgs = ["-NoProfile", "-NonInteractive", "-File", host, "-RunnerPid", String(process.pid),
  ...(suite === "lagune" ? ["-CheckIdleMcpBrowser"] : [])];
const cli = path.join(app, "node_modules/@playwright/test/cli.js");
const sha256 = async file => createHash("sha256").update(await readFile(file)).digest("hex");
const delay = ms => new Promise(resolve => setTimeout(resolve, ms));
const record = { tag, repeats, startedUtc: new Date().toISOString(), commit: gitRead("rev-parse", "HEAD"),
  status: gitRead("status", "--short"), node: process.version, wasm: {}, cases: [], throttlePairs: [] };

record.wasm.simd = {};
for (const name of ["hestia_core.js", "hestia_core_bg.wasm"]) {
  const relative = path.join("engine-v2", "simd", name);
  const digest = await sha256(path.join(app, "dist", relative));
  assert.equal(digest, await sha256(path.join(app, "public", relative)), `Rebuild before measuring: ${relative}`);
  record.wasm.simd[name] = digest;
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

const ownedBrowserStarts = new Map();
function verifyHost(sample) {
  if (sample.phase === "before") ownedBrowserStarts.clear();
  for (const proc of sample.processes) {
    if (proc.kind !== "chrome" || !proc.created) continue;
    // Chrome can outlive its own terminating Playwright worker by one WMI sample.
    // Pair the PID with creation time so PID reuse never exempts a foreign browser.
    if (proc.own) ownedBrowserStarts.set(proc.pid, proc.created);
    else if (ownedBrowserStarts.get(proc.pid) === proc.created) proc.own = true;
  }
  if (monitorError) throw monitorError;
  assert(sample.power.read && sample.power.acLineStatus === 1, `AC power missing: ${sample.phase}`);
  // The PowerShell command that launched this runner can contain its script name.
  const outsiders = sample.processes.filter(proc => !proc.own && ["chrome", "benchmark"].includes(proc.kind) &&
    !(proc.pid === process.ppid && /^(pwsh|powershell)(\.exe)?$/i.test(proc.name)));
  assert(outsiders.length === 0, `Concurrent Chrome/Playwright/benchmark: ${JSON.stringify(outsiders)}`);
}

function percentile(values, fraction) {
  if (!values.length) return null;
  const sorted = values.toSorted((a, b) => a - b);
  return sorted[Math.ceil(sorted.length * fraction) - 1];
}

const stepBudgetMs = 16.7;

function evaluateRelease(steps) {
  let bodies = 0;
  let lastRelease = -1;
  let completedAt = -1;
  let last;
  for (const [index, { report }] of steps.entries()) {
    last = report;
    bodies += report.releasedBodies;
    if (report.releasedBodies > 0) lastRelease = index;
    if (bodies && !report.generationPending && !report.connectivityPending && !report.releaseQueueLength) {
      completedAt = index;
      break;
    }
  }
  const complete = completedAt >= 0;
  return {
    complete,
    bodies,
    steps: complete ? completedAt + 1 : null,
    simulationMs: complete ? (completedAt + 1) * (1000 / 60) : null,
    lastBodyStep: lastRelease >= 0 ? steps[lastRelease].report.step : null,
    wallMs: complete ? steps[completedAt].endedAt - steps[0].startedAt : null,
    longestStepMs: complete ? Math.max(...steps.slice(0, completedAt + 1).map(({ report }) => report.totalMs)) : null,
    pendingAtEnd: { generation: last.generationPending, connectivity: last.connectivityPending, release: last.releaseQueueLength },
  };
}

function evaluateMovingBodies(steps) {
  const bins = new Map();
  let firstOverBudget;
  let minOverBudgetCount = null;
  for (const { report } of steps) {
    const { movingBodies: count, totalMs, step } = report;
    const lower = count === 0 ? 0 : Math.floor((count - 1) / 25) * 25 + 1;
    const bin = bins.get(lower) ?? [];
    bin.push(totalMs);
    bins.set(lower, bin);
    if (totalMs <= stepBudgetMs) continue;
    firstOverBudget ??= { step, count, totalMs };
    minOverBudgetCount = Math.min(minOverBudgetCount ?? count, count);
  }
  return { firstOverBudget, minOverBudgetCount,
    ranges: [...bins].sort(([a], [b]) => a - b).map(([lower, times]) => ({
      lower, upper: lower ? lower + 24 : 0, steps: times.length, stepP95Ms: percentile(times, 0.95),
      maxStepMs: Math.max(...times), stepsAbove16_7: times.filter(time => time > stepBudgetMs).length,
    })) };
}

function evaluateRecovery(seconds, startAt) {
  const lastSlow = seconds.findLastIndex(sample => sample.steps < 59);
  if (lastSlow < 0) return { status: seconds.length ? "never-slowed" : "unobserved" };
  const recovered = seconds[lastSlow + 3];
  return recovered
    ? { status: "recovered", afterMs: recovered.startAt + 1000 - startAt }
    : { status: "not-recovered" };
}

function evaluateBalance(steps) {
  let maxCellError = 0, maxMassErrorKg = 0;
  for (const { report } of steps) {
    const cells = report.terrainCells + report.bodyCells + report.particleCells + report.directRemovedCellsTotal + report.unspawnedCells;
    const massKg = report.terrainMassKg + report.bodyMassKg + report.particleMassKg +
      report.directRemovedMassKg + report.unspawnedMassKg;
    maxCellError = Math.max(maxCellError, Math.abs(report.initialCells - cells));
    maxMassErrorKg = Math.max(maxMassErrorKg, Math.abs(report.initialMassKg - massKg));
  }
  const { initialCells, terrainCells, bodyCells, particleCells, directRemovedCellsTotal, unspawnedCells, initialMassKg,
    terrainMassKg, bodyMassKg, particleMassKg, directRemovedMassKg, unspawnedMassKg } = steps.at(-1).report;
  return { maxCellError, maxMassErrorKg, final: { initialCells, terrainCells, bodyCells, particleCells,
    directRemovedCellsTotal, unspawnedCells, initialMassKg, terrainMassKg, bodyMassKg, particleMassKg, directRemovedMassKg, unspawnedMassKg } };
}

function evaluateDebris(steps) {
  const reports = steps.map(({ report }) => report);
  const last = reports.at(-1);
  const peak = key => Math.max(...reports.map(report => report[key]));
  const sum = key => reports.reduce((total, report) => total + report[key], 0);
  return {
    peakBodies: peak("bodyCount"),
    bodiesAtEnd: last.bodyCount,
    awakeAtEnd: last.activeBodies,
    queuedAtEnd: last.releaseQueueLength,
    maxWaitSteps: Math.max(last.releaseWaitMaxSteps, peak("oldestQueuedWaitSteps")),
    completedMaxWaitSteps: last.releaseWaitMaxSteps,
    completedMeanWaitSteps: last.releaseWaitMeanSteps,
    oldestQueuedWaitStepsAtEnd: last.oldestQueuedWaitSteps,
    peakOldestQueuedWaitSteps: peak("oldestQueuedWaitSteps"),
    overloadParticleFragments: sum("overloadParticleFragments"),
    overloadParticleSteps: reports.filter(report => report.overloadParticleFragments > 0).length,
    escapedDebrisBodies: sum("escapedDebrisBodies"),
    escapedDebrisCells: sum("escapedDebrisCells"),
    returnStats: last.returnStats,
    returnTransfers: reports.flatMap(({ step, returnTransfers }) => returnTransfers.map(transfer => ({
      step,
      ...transfer,
      cellDeviation: transfer.terrainCells - transfer.beforeCells,
      massDeviationKg: transfer.terrainMassKg - transfer.beforeMassKg,
    }))),
  };
}

function evaluateRepeatedSpheres(steps, lastSphereStep, stepsAboveBudget, balance, debris) {
  const reports = steps.map(({ report }) => report);
  const last = reports.at(-1);
  const atLastSphere = reports.find(report => report.step === lastSphereStep);
  const returnedAndRemaining = last.returnStats.bodies + last.bodyCount;
  const terrainReturnRate = returnedAndRemaining ? last.returnStats.terrainBodies / returnedAndRemaining : null;
  return {
    lastWavePeak: Math.max(...reports.filter(report => report.step >= lastSphereStep).map(report => report.bodyCount)),
    bodiesAtLastSphere: atLastSphere.bodyCount,
    awakeAtLastSphere: atLastSphere.activeBodies,
    terrainReturnRate,
    acceptance: {
      noPendingFragments: !last.releaseQueueLength && !last.generationPending &&
        !last.connectivityPending,
      bodyCountDropped: last.bodyCount < debris.peakBodies,
      terrainReturnTarget: terrainReturnRate !== null && terrainReturnRate >= 0.8,
      massBalanced: balance.maxCellError === 0 && balance.maxMassErrorKg === 0,
      withinStepBudget: stepsAboveBudget === 0,
      withinFragmentWaitBudget: debris.maxWaitSteps <= 60,
    },
  };
}

function completedChanges(completed, steps) {
  const stepEnds = new Map(steps.map(({ report, endedAt }) => [report.step, endedAt]));
  return completed.flatMap((frame, frameIndex) => frame.shown
    .filter(timing => frame.changedSteps.includes(timing.step) && stepEnds.has(timing.step))
    .map(timing => {
      const endedAt = stepEnds.get(timing.step);
      let framesToCompletion = 1;
      for (let i = frameIndex - 1; i >= 0 && completed[i].completedAt > endedAt; i--) framesToCompletion++;
      return { ...timing, framesToCompletion };
    }));
}

function evaluate({ kind, firstStep, stepCount, measurements, stationaryRefreshMs, changedPixels,
  settled, observationLimitReached, duringCollapse, sphereSchedule }, fps) {
  const steps = measurements.steps.filter(({ report }) => report.step >= firstStep && report.step < firstStep + stepCount);
  assert.equal(steps.length, stepCount);
  assert(steps.every(({ report }, index) => report.step === firstStep + index && Number.isFinite(report.totalMs)));
  const values = steps.map(({ report }) => report.totalMs);
  const above16_7 = values.filter(value => value > stepBudgetMs).length;
  const collapse = kind === "halle" || kind === "turm";
  const balance = evaluateBalance(steps);
  const debris = evaluateDebris(steps);
  let worst;
  for (let start = 0; start + 60 <= values.length; start++) {
    const window = values.slice(start, start + 60);
    const meanMs = window.reduce((sum, time) => sum + time, 0) / window.length;
    if (!worst || meanMs > worst.meanMs) worst = { firstStep: steps[start].report.step, meanMs,
      above16_7: window.filter(value => value > stepBudgetMs).length, longestMs: Math.max(...window) };
  }
  const startAt = steps[0].endedAt;
  const endAt = steps.at(-1).endedAt;
  const durationMs = endAt - steps[0].startedAt;
  const frames = measurements.frames.filter(frame => frame.submittedAt >= startAt && frame.submittedAt <= endAt);
  const completed = measurements.frames.filter(frame => frame.completedAt !== undefined);
  const completedInWindow = completed.filter(frame => frame.completedAt >= startAt && frame.completedAt <= endAt);
  const completedGaps = completedInWindow.slice(1).map((frame, index) => frame.completedAt - completedInWindow[index].completedAt);
  const timedCompleted = completedInWindow.filter(frame => frame.submittedAt >= startAt && frame.gpu);
  const changes = completedChanges(completed, steps);
  const firstVisibleChange = steps.find(({ report, changes }) => kind === "haufen"
    ? changes.createdBodies > 0 : report.removedCells > 0);
  const changeFrame = measurements.frames.find(frame => frame.changedSteps.includes(firstVisibleChange?.report.step));
  const allShown = frames.flatMap(frame => frame.shown);
  const gpu = frames.flatMap(frame => frame.gpu ? [frame.gpu] : []);
  const refreshMedian = percentile(stationaryRefreshMs, 0.5);
  const intervals = frames.slice(1).map((frame, index) => frame.submittedAt - frames[index].submittedAt);
  const targetSceneIntervalMs = fps ? 1000 / Number(fps) : refreshMedian;
  const fullSeconds = measurements.timeScale.filter(sample => sample.startAt >= steps[0].startedAt &&
    sample.startAt + 1000 <= steps.at(-1).endedAt);
  const scale = fullSeconds.map(sample => sample.factor);
  const seconds = fullSeconds.map(sample => {
    const inSecond = (time) => time >= sample.startAt && time < sample.startAt + 1000;
    const sceneFrames = frames.filter(frame => inSecond(frame.submittedAt)).length;
    const completedSceneFrames = completedInWindow.filter(frame => inSecond(frame.completedAt)).length;
    const gaps = intervals.filter((_, index) => inSecond(frames[index + 1].submittedAt));
    return { ...sample, afterMs: sample.startAt - steps[0].startedAt, sceneFrames, completedSceneFrames,
      maxSceneGapMs: gaps.length ? Math.max(...gaps) : null,
      sceneGapsOverTwoIntervals: targetSceneIntervalMs ? gaps.filter(gap => gap > 2 * targetSceneIntervalMs).length : null };
  });
  const peak = key => Math.max(...steps.map(({ report }) => report[key]));
  const sum = key => steps.reduce((total, { report }) => total + report[key], 0);
  return {
    kind, changedPixels, adapter: measurements.adapter, steps: steps.length, worst60: worst,
    durationMs, settled, observationLimitReached, duringCollapse, seconds,
    meanMs: values.reduce((sum, value) => sum + value, 0) / values.length,
    above16_7, longestMs: Math.max(...values),
    movingBodiesPeak: peak("movingBodies"),
    activeBodiesPeak: peak("activeBodies"),
    spawnedHaufenBodies: peak("spawnedHaufenBodies"),
    escapedOverWall: peak("escapedOverWall"),
    escapedThroughWall: peak("escapedThroughWall"),
    escapedThroughFloor: peak("escapedThroughFloor"),
    haufenHeightPeakM: peak("haufenHeightM"),
    particles: sum("particles"),
    returnedBodies: sum("returnedBodies"),
    release: kind === "sphere" || kind === "grenade" ? evaluateRelease(steps) : undefined,
    movingBodies: kind === "haufen" ? evaluateMovingBodies(steps) : undefined,
    recovery: kind === "haufen" || collapse ? evaluateRecovery(fullSeconds, steps[0].startedAt) : undefined,
    balance,
    debris,
    repeatedSpheres: kind === "repeat-sphere"
      ? evaluateRepeatedSpheres(steps, sphereSchedule.at(-1).step, above16_7, balance, debris) : undefined,
    damage: { terrainCells: sum("impactTerrainCells"), bodyCells: sum("impactBodyCells"),
      bodyFragments: sum("impactBodyFragments"), pendingAtEnd: steps.at(-1).report.impactPending },
    observedStepsPerSecond: 1000 * (steps.length - 1) / (steps.at(-1).startedAt - steps[0].startedAt),
    idleRafHz: refreshMedian ? 1000 / refreshMedian : null,
    displayFps: intervals.length ? 1000 * intervals.length / intervals.reduce((a, b) => a + b, 0) : null,
    minSubmittedSceneFps: seconds.length ? Math.min(...seconds.map(second => second.sceneFrames)) : null,
    completedFps: completedGaps.length ? 1000 * completedGaps.length / completedGaps.reduce((a, b) => a + b, 0) : null,
    minCompletedSceneFps: seconds.length ? Math.min(...seconds.map(second => second.completedSceneFrames)) : null,
    largestCompletedGapMs: completedGaps.length ? Math.max(...completedGaps) : null,
    completedGapsOver100Ms: completedGaps.filter(gap => gap > 100).length,
    gpuTimedCompletedFrames: timedCompleted.length,
    gpuSceneBusyPercent: timedCompleted.length && endAt > startAt
      ? 100 * timedCompleted.reduce((ms, frame) => ms + frame.gpu.frameMs, 0) / (endAt - startAt) : null,
    gpuLoadP50Ms: percentile(gpu.flatMap(frame => frame.loadMs ?? []), 0.5),
    gpuLoadP95Ms: percentile(gpu.flatMap(frame => frame.loadMs ?? []), 0.95),
    changes,
    visibility: { totalChanges: changes.length, changesBeyondTwoFrames: changes.filter(change => change.framesToCompletion > 2).length,
      maxFramesToCompletion: changes.length ? Math.max(...changes.map(change => change.framesToCompletion)) : null,
      withinTwoCompletedFrames: changes.length > 0 && changes.every(change => change.framesToCompletion <= 2) },
    cpuFrameIntervalP50Ms: percentile(intervals, 0.5),
    cpuFrameIntervalP95Ms: percentile(intervals, 0.95),
    cpuFrameIntervalMaxMs: intervals.length ? Math.max(...intervals) : null,
    targetSceneIntervalMs,
    sceneGapsOverTwoIntervals: targetSceneIntervalMs && intervals.length
      ? intervals.filter(interval => interval > 2 * targetSceneIntervalMs).length : null,
    timeScaleMin: scale.length ? Math.min(...scale) : null,
    timeScaleMean: scale.length ? scale.reduce((total, factor) => total + factor, 0) / scale.length : null,
    belowTimeScaleFloorSeconds: scale.filter(factor => factor < measurements.plannedMinimumTimeScale).length,
    gpuFrameP95Ms: percentile(gpu.map(frame => frame.frameMs), 0.95),
    gpuFrameMaxMs: gpu.length ? Math.max(...gpu.map(frame => frame.frameMs)) : null,
    gpuRasterP95Ms: percentile(gpu.map(frame => frame.rasterMs), 0.95),
    gpuLightP95Ms: percentile(gpu.map(frame => frame.halfLightMs), 0.95),
    gpuLightMaxMs: gpu.length ? Math.max(...gpu.map(frame => frame.halfLightMs)) : null,
    gpuComposeP95Ms: percentile(gpu.map(frame => frame.composeMs), 0.95),
    editStepToImage: changeFrame?.shown.find(sample => sample.step === firstVisibleChange.report.step),
    shownSteps: { count: allShown.length, submitP95Ms: percentile(allShown.map(step => step.toSubmitMs), 0.95),
      doneP95Ms: percentile(allShown.flatMap(step => step.toDoneMs === undefined ? [] : [step.toDoneMs]), 0.95) },
  };
}

async function stopTestTree(child) {
  // The test, Chromium and Vite form an owned process tree. Kill only that tree on an invalid run.
  if (!child.pid || child.exitCode !== null || child.signalCode !== null) return;
  await execChild(path.join(process.env.SystemRoot, "System32/taskkill.exe"), ["/PID", String(child.pid), "/T", "/F"]).result;
}

async function runCase(variant, repeat, position) {
  const { label, gpu, kind, count, workBudgetMs, simd, fps, present, lightProfile, trace, steps, gpuLoad, queueLimit } = variant;
  const relativeDir = path.join(`repeat-${String(repeat).padStart(2, "0")}`, label);
  const directory = path.join(output, relativeDir);
  const dxgi = record.dxgi.find(adapter => adapter.Device === deviceIds[gpu]);
  const item = { ...variant, repeat, position, dxgi, host: [] };
  const fixedSteps = steps ?? (suite ? (kind === "haufen" ? 1800 : 300) : undefined);
  record.cases.push(item);
  const sample = async phase => {
    const measurement = await hostSample(phase);
    item.host.push(measurement);
    verifyHost(measurement);
  };
  await sample("before");
  await mkdir(directory, { recursive: true });
  const { child, result } = execChild(process.execPath,
    [cli, "test", "--config", "playwright.engine-v2.config.ts", "--grep", `^.*Messfall ${kind}${count ? ` ${count}` : ""}$`], {
    env: { ...process.env, PLAYWRIGHT_BROWSERS_PATH: "C:/IFI_SourceCode/Utils/ms-playwright",
      HESTIA_V2_SERIES: "1", HESTIA_V2_SIMD: String(simd), HESTIA_V2_GPU: gpu, HESTIA_V2_FPS: fps,
      HESTIA_V2_WORK_BUDGET: workBudgetMs === undefined ? "" : String(workBudgetMs),
      HESTIA_V2_PRESENT: present, HESTIA_V2_LIGHT_PROFILE: lightProfile ?? "",
      HESTIA_V2_LIGHT_PARITY: suite === "light-parity" ? "1" : "",
      HESTIA_V2_COMPOSITOR_CAPTURE: suite === "gpu-visual" ? "1" : "",
      HESTIA_V2_CHROME_TRACE: trace ? "1" : "",
      HESTIA_V2_STEP_COUNT: fixedSteps === undefined ? "" : String(fixedSteps),
      HESTIA_V2_GPU_LOAD: gpuLoad ? String(gpuLoad) : "",
      HESTIA_V2_QUEUE_LIMIT: queueLimit ? String(queueLimit) : "",
      HESTIA_V2_LAGOON: kind === "lagune" ? (variant.captureLagoon ? "capture" : "timing") : "",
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
  const raw = files.find(folder => folder.files.includes("browser.json"));
  if (raw) item.browserPath = path.join(relativeDir, raw.name, "browser.json");
  assert.equal(testResult.code, 0, `Playwright failed for repeat ${repeat}, ${label}: ${testResult.signal ?? testResult.code}`);
  assert(raw, `Missing browser.json for ${label}`);
  const browser = JSON.parse(await readFile(path.join(output, item.browserPath), "utf8"));
  item.browserVersion = browser.browser;
  assert.equal(browser.present, present);
  assert.equal(browser.fps, fps);
  assert.equal(browser.simd, String(simd));
  assert.equal(browser.queueLimit, queueLimit);
  assert.equal(browser.gpuLoad, gpuLoad);
  assert.equal(browser.runs.length, 1);
  assert.equal(browser.runs[0].kind, kind);
  assert.equal(browser.runs[0].count, count);
  assert.equal(browser.runs[0].workBudgetMs, workBudgetMs);
  assert.equal(browser.runs[0].measurements.queueLimit, queueLimit ?? (kind === "lagune" ? 1 : 2));
  if (fixedSteps !== undefined) assert.equal(browser.runs[0].stepCount, fixedSteps);
  assert.equal(browser.runs[0].measurements.adapter?.device.toLowerCase(), dxgi.Device, "WebGPU does not match the expected DXGI adapter");
  item.luidObservedInWddm = item.host.some(sample => sample.gpuRows.some(row =>
    row?.Name.toLowerCase().includes(dxgi.Luid.toLowerCase())));
  item.result = evaluate(browser.runs[0], fps);
  if (kind === "lagune") {
    const run = browser.runs[0];
    const experiment = browser.lagoon;
    const budgetMs = gpu === "rtx" ? 8 : 16;
    const timedPasses = {};
    const frames = run.measurements.frames.filter(frame =>
      frame.frame >= experiment.firstBudgetFrame && frame.frame <= experiment.lastBudgetFrame);
    const gpuTimes = frames.flatMap(frame => frame.gpu ? [frame.gpu] : []);
    assert(gpuTimes.length >= (variant.captureLagoon ? 30 : 360), "GPU observation window too short");
    for (const frame of frames.filter(frame => frame.gpu && frame.completedAt !== undefined)) {
      assert(frame.gpu.frameMs <= frame.completedAt - frame.renderStartedAt + 2,
        `GPU timestamp span exceeds encode-to-fence interval in frame ${frame.frame}`);
    }
    const passes = ["frameMs", "rasterMs", "plantsMs", "waterMs", "halfLightMs", "composeMs"];
    if (gpuTimes.some(times => times.shadowUpdateMs !== undefined)) passes.push("shadowUpdateMs");
    for (const pass of passes) {
      const times = gpuTimes.map(times => times[pass]);
      assert(times.every(time => Number.isFinite(time) && time >= 0), `Invalid ${pass} timestamp`);
      timedPasses[pass] = { p50: percentile(times, 0.5), p95: percentile(times, 0.95), max: Math.max(...times) };
    }
    const aboveBudget = gpuTimes.filter(frame => frame.frameMs > budgetMs).length;
    const explosion = item.result.changes.find(change => change.step === run.firstStep);
    assert(explosion, "Explosion never reached a completed scene frame");
    item.result.lagoon = {
      ...experiment, timedPasses, timedFrames: gpuTimes.length, framesWithoutTimestamps: frames.length - gpuTimes.length,
      budgetMs, framesOverBudget: aboveBudget, explosion,
      acceptance: {
        allTimedFramesWithinBudget: aboveBudget === 0,
        visibleTerrainAtOneKm: experiment.scene.visibleTerrainMeters >= 1000,
        sphereStepsWithinBudget: item.result.above16_7 === 0 && item.result.worst60.meanMs <= 8,
        withinTwoCompletedFrames: explosion.framesToCompletion <= 2,
        withinTwoCapturedFrames: browser.compositor ? browser.compositor.framesToChange !== null &&
          browser.compositor.framesToChange <= 2 : null,
      },
    };
  }
  if (suite) {
    const { measurements } = browser.runs[0];
    const settled = measurements.frames.filter(frame => frame.step >= 520 && frame.gpu);
    const completed = measurements.frames.filter(frame => frame.completedAt !== undefined);
    item.result.settledLightP95Ms = percentile(settled.map(frame => frame.gpu.halfLightMs), 0.95);
    if (browser.parity) item.result.parity = browser.parity;
    if (browser.compositor) item.result.compositor = browser.compositor;
    item.result.repeatedPresents = measurements.repeatedPresents?.length ?? 0;
    item.result.skippedGpuBusy = completed.reduce((sum, frame) => sum + frame.skipped.gpuBusy, 0);
    item.result.skippedThrottle = completed.reduce((sum, frame) => sum + frame.skipped.throttle, 0);
    item.result.submitGapsOver100Ms = completed.filter(frame => frame.cpuIntervalMs > 100).length;
  }
}

let opened = false;
let timeout;
try {
  await Promise.race([mainsReady, new Promise((_, reject) => {
    timeout = setTimeout(() => reject(new Error("Power/lock monitor did not start")), 15_000);
  })]);
  clearTimeout(timeout);
  if (suite === "lagune") await mkdir(path.dirname(output), { recursive: true });
  await mkdir(output);
  opened = true;
  const adapters = await execChild(pwsh, ["-NoProfile", "-NonInteractive", "-File", dxgiProbe]).result;
  assert.equal(adapters.code, 0, `DXGI adapter lookup failed: ${adapters.error ?? adapters.stderr}`);
  record.dxgi = JSON.parse(adapters.stdout);
  for (const device of Object.values(deviceIds)) {
    assert.equal(record.dxgi.filter(adapter => adapter.Device === device).length, 1, `DXGI adapter must match once: ${device}`);
  }
  for (let repeat = 1; repeat <= repeats; repeat++) {
    const cases = measurementCases(repeat).filter(item => !values.case || item.label === values.case);
    assert(cases.length, `No case named ${values.case} in ${suite}`);
    for (const [index, variant] of cases.entries()) {
      try {
        await runCase(variant, repeat, index + 1);
      } catch (error) {
        record.cases.at(-1).invalid = error.message;
        throw error;
      } finally {
        await writeFile(path.join(output, "raw.json"), JSON.stringify(record, null, 2));
      }
    }
    const round = record.cases.filter(item => item.repeat === repeat);
    if (!suite) record.throttlePairs.push(...throttlePairs(round).map(pair => ({ repeat, ...pair })));
  }
  if (monitorError) throw monitorError;
  if (!suite) {
    record.summaries = summarizeCases(record.cases, repeats);
    record.differences = compareMedians(record.summaries);
  }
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
