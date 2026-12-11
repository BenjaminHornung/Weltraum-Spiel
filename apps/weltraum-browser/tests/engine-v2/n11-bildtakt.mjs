import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { spawnSync } from "node:child_process";
import { mkdir, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { chromium } from "@playwright/test";

const { values } = parseArgs({ options: {
  "base-url": { type: "string", default: "http://127.0.0.1:5197" },
  commit: { type: "string" },
  "sample-ms": { type: "string", default: "1000" },
} });
const sampleMs = Number(values["sample-ms"]);
assert(Number.isInteger(sampleMs) && sampleMs >= 1000 && sampleMs <= 10000,
  "--sample-ms must be 1000..10000");
assert.match(values.commit ?? "", /^[0-9a-f]{40}$/i, "--commit must be a full 40-character commit SHA");

const app = fileURLToPath(new URL("../../", import.meta.url));
const repoRoot = path.resolve(app, "../..");
const outputDir = path.resolve(app, "../../docs/hestia/engine-v2/phase-4/schutt-1b/rohdaten/bildtakt");
await mkdir(outputDir, { recursive: true });

const resolvedCommitResult = spawnSync("git", ["rev-parse", "--verify", `${values.commit}^{commit}`],
  { cwd: repoRoot, encoding: "utf8" });
assert.equal(resolvedCommitResult.status, 0,
  `--commit is not available in this repository: ${resolvedCommitResult.stderr || resolvedCommitResult.stdout}`);
const commit = resolvedCommitResult.stdout.trim();
const threadedWasmCommitPath = "apps/weltraum-browser/public/engine-v2/threaded-simd/hestia_core_bg.wasm";
const commitWasmResult = spawnSync("git", ["show", `${commit}:${threadedWasmCommitPath}`],
  { cwd: repoRoot, encoding: null, maxBuffer: 128 * 1024 * 1024 });
assert.equal(commitWasmResult.status, 0,
  `Could not read ${threadedWasmCommitPath} from commit ${commit}: ${commitWasmResult.stderr?.toString("utf8")}`);
const commitWasmSha256 = createHash("sha256").update(commitWasmResult.stdout).digest("hex");
const rendererSourcePath = "apps/weltraum-browser/src/engine-v2/renderer.ts";
const rendererSourceResult = spawnSync("git", ["show", `${commit}:${rendererSourcePath}`],
  { cwd: repoRoot, encoding: "utf8", maxBuffer: 8 * 1024 * 1024 });
assert.equal(rendererSourceResult.status, 0,
  `Could not read ${rendererSourcePath} from commit ${commit}: ${rendererSourceResult.stderr || rendererSourceResult.stdout}`);
const rendererSource = rendererSourceResult.stdout;
const canRenderSourceMatches = [...rendererSource.matchAll(/canRender\s*:\s*\(\s*\)\s*=>\s*([^,\r\n}]+)/g)];
assert.equal(canRenderSourceMatches.length, 1, `Expected one source canRender expression in ${rendererSourcePath}`);
const rendererSubmitPathVerified = /device\.queue\.submit\(\[encoder\.finish\(\)\]\)/.test(rendererSource) &&
  /device\.queue\.onSubmittedWorkDone\(\)/.test(rendererSource);
assert(rendererSubmitPathVerified, `Could not verify the render submit/completion path in ${rendererSourcePath}`);
const renderMethodStartAt = rendererSource.indexOf("function render(");
const renderMethodEndAt = rendererSource.indexOf("\n  return {", renderMethodStartAt);
const renderMethodSource = renderMethodStartAt >= 0 && renderMethodEndAt > renderMethodStartAt
  ? rendererSource.slice(renderMethodStartAt, renderMethodEndAt) : "";
const rendererFrameSubmitCount = [...renderMethodSource.matchAll(/\bsubmit\(encoder\)/g)].length;
assert.equal(rendererFrameSubmitCount, 1, `Expected one GPU queue submission in renderer.render() in ${rendererSourcePath}`);
const indexSourcePath = "apps/weltraum-browser/src/engine-v2/index.ts";
const indexSourceResult = spawnSync("git", ["show", `${commit}:${indexSourcePath}`],
  { cwd: repoRoot, encoding: "utf8", maxBuffer: 8 * 1024 * 1024 });
assert.equal(indexSourceResult.status, 0,
  `Could not read ${indexSourcePath} from commit ${commit}: ${indexSourceResult.stderr || indexSourceResult.stdout}`);
const gateCallAt = indexSourceResult.stdout.indexOf("renderer.canRender()");
const renderCallAt = indexSourceResult.stdout.indexOf("renderer.render(camera.view)", gateCallAt);
assert(gateCallAt >= 0 && renderCallAt > gateCallAt && renderCallAt - gateCallAt < 2000,
  `Could not verify the product canRender-to-render call path in ${indexSourcePath}`);
const indexSourceSha256 = createHash("sha256").update(indexSourceResult.stdout).digest("hex");

const f1Edits = [{ step: 30, kind: "sphere", cell: [72, 24, 52], radius: 8, impulse: 2 }];
const hallSphereEdits = Array.from({ length: 120 }, (_, index) => ({
  step: 1 + 10 * index,
  kind: "sphere",
  cell: [28 + 9 * (index % 12), 37, 12 + 10 * Math.floor(index / 12)],
  radius: 5,
  impulse: 2,
}));
const quietFields = ["particleCells", "flightPackets", "looseActiveCells", "activeBodies", "releaseQueueLength",
  "pendingImpactCells", "impactPending", "detachedWaitingCells", "generationPending", "connectivityPending",
  "fracturePlansPending", "editsWaiting", "editsInProgress", "returnWorkUnits", "returnCommitDemandUnits",
  "returnBudgetBlockedBodies"];
const fixtures = [
  { id: "F1", query: { engineV2: "stadtblock", stadtfall: "F1" }, activeStep: 60, quietAfterStep: 600, maxStep: 600,
    edits: f1Edits, stateHashStep: 600 },
  { id: "hall-spheres", query: { engineV2: "einsturz", bauwerk: "halle" }, activeStep: 600, quietAfterStep: 2400,
    maxStep: 2400, edits: hallSphereEdits, stateHashStep: 1800 },
];
const modes = ["ohne", "mit"];
const dateStamp = new Date().toISOString().replaceAll(":", "-").replaceAll(".", "-");
const output = path.join(outputDir, `modusvergleich-${dateStamp}-${commit.slice(0, 8)}.json`);

function summarize(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const quantile = p => sorted[Math.max(0, Math.ceil(p * sorted.length) - 1)] ?? null;
  return { n: values.length, p50: quantile(.5), p95: quantile(.95), p99: quantile(.99), max: quantile(1) };
}

function probeWindowMonitor(titleMarker, browserPid) {
  const helper = path.join(path.dirname(fileURLToPath(import.meta.url)), "n11-display.ps1");
  const result = spawnSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-File", helper,
    "-BrowserPid", String(browserPid), "-TitleMarker", titleMarker],
  { encoding: "utf8", windowsHide: true });
  assert.equal(result.status, 0, `Monitor probe failed: ${result.stderr || result.stdout}`);
  return JSON.parse(result.stdout.trim());
}

function summarizeWindowProbe(probe) {
  return {
    hwnd: probe.hwnd,
    pid: probe.pid,
    title: probe.title,
    windowVisible: probe.windowVisible,
    windowMinimized: probe.windowMinimized,
    windowIsForeground: probe.windowIsForeground,
    windowCloaked: probe.windowCloaked,
    cloakQueryHresult: probe.cloakQueryHresult,
    foregroundWindow: probe.foregroundWindow,
    monitorDevice: probe.monitorDevice,
    displayModes: probe.activeDisplayConfig?.paths?.map(({ sourceGdi, refreshHz, monitorName }) =>
      ({ sourceGdi, refreshHz, monitorName })) ?? [],
  };
}

function instrumentEngineBundle(source) {
  const canRenderPattern = /canRender:\s*\(\)\s*=>\s*([^,}]+)/g;
  const canRenderMatches = [...source.matchAll(canRenderPattern)];
  assert.equal(canRenderMatches.length, 1, "Expected one bundled renderer.canRender gate");
  const canRenderExpression = canRenderMatches[0][1];
  const instrumentedCanRender = `canRender:()=>{const allowed=(${canRenderExpression});` +
    `if(window.__n11){if(allowed){window.__n11.renderAllowed++;window.__n11.awaitingProductSubmit=true;}` +
    `else{window.__n11.gpuBusy++;window.__n11.awaitingProductSubmit=false;}}return allowed}`;
  source = source.replace(canRenderPattern, instrumentedCanRender);

  // In the pinned preview bundle, fe is the animate callback that receives each product RAF.
  const rafLoopPattern = /function\s+([A-Za-z_$][\w$]*)\(e\)\{U\|\|/g;
  const rafLoopMatches = [...source.matchAll(rafLoopPattern)];
  assert.equal(rafLoopMatches.length, 1, "Expected one bundled engine-v2 RAF loop");
  const rafLoop = rafLoopMatches[0][0];
  source = source.replace(rafLoopPattern, match => match.replace("{U||",
    "{window.__n11&&(window.__n11.rafCallbacks++,window.__n11.fullSceneEndSubmissionFrameIndex===null&&window.__n11.lastStep>=1&&window.__n11.lastStep<=window.__n11.fullSceneEndStep&&(window.__n11.fullSceneRafCallbacks++,window.__n11.fullSceneInvisibleRafCallbacks+=(document.visibilityState==='visible'?0:1),window.__n11.fullSceneUnfocusedRafCallbacks+=(document.hasFocus()?0:1)));U||"));
  return { source, canRenderExpression, rafLoop };
}

async function sample(page, label) {
  return page.evaluate(async ({ label, sampleMs }) => {
    const state = window.__n11;
    if (!state.queueCapture?.installed)
      throw new Error(`WebGPU queue timestamp capture is unavailable: ${state.queueCapture?.error ?? "not installed"}`);
    const start = performance.now();
    const startEpochMs = performance.timeOrigin + start;
    const before = {
      rafCallbacks: state.rafCallbacks,
      renderAllowed: state.renderAllowed,
      gpuBusy: state.gpuBusy,
      queueSubmissions: state.queueSubmissions.length,
      measurementFrames: window.__engineV2?.frames.length ?? null,
      step: state.lastStep,
      report: state.latestReport,
      visibilityState: document.visibilityState,
      focused: document.hasFocus(),
      windowEventIndex: state.windowEvents.length,
    };
    const timestamps = [];
    await new Promise(resolve => {
      let done = false;
      const finish = () => { if (!done) { done = true; resolve(); } };
      const tick = at => {
        timestamps.push({ at, visible: document.visibilityState === "visible", focused: document.hasFocus() });
        if (at - start < sampleMs) requestAnimationFrame(tick);
        else finish();
      };
      requestAnimationFrame(tick);
      setTimeout(finish, sampleMs + 1500);
    });
    const elapsedMs = performance.now() - start;
    const after = {
      rafCallbacks: state.rafCallbacks,
      renderAllowed: state.renderAllowed,
      gpuBusy: state.gpuBusy,
      queueSubmissions: state.queueSubmissions.length,
      measurementFrames: window.__engineV2?.frames.length ?? null,
      step: state.lastStep,
      report: state.latestReport,
      visibilityState: document.visibilityState,
      focused: document.hasFocus(),
      windowEventIndex: state.windowEvents.length,
    };
    const queueRecords = state.queueSubmissions.slice(before.queueSubmissions, after.queueSubmissions);
    const measuredFrames = before.measurementFrames === null ? []
      : window.__engineV2.frames.slice(before.measurementFrames, after.measurementFrames);
    const captureWaitStarted = performance.now();
    const completionDeadline = captureWaitStarted + 1000;
    while (performance.now() < completionDeadline && (
      queueRecords.some(frame => frame.completionRequestedAtMs !== null && frame.completedAtMs === null && !frame.completionError) ||
      measuredFrames.some(frame => !Number.isFinite(frame.completedAt))
    )) await new Promise(resolve => setTimeout(resolve, 5));
    const completionCaptureWaitMs = +(performance.now() - captureWaitStarted).toFixed(1);
    let gpuTimingCaptureWaitMs = 0;
    if (measuredFrames.length) {
      const gpuWaitStarted = performance.now();
      const gpuDeadline = gpuWaitStarted + 300;
      let lastGpuReadCount = measuredFrames.filter(frame => Number.isFinite(frame.gpuReadAt)).length;
      let lastGpuReadChange = gpuWaitStarted;
      while (performance.now() < gpuDeadline && performance.now() - lastGpuReadChange < 50) {
        await new Promise(resolve => setTimeout(resolve, 5));
        const gpuReadCount = measuredFrames.filter(frame => Number.isFinite(frame.gpuReadAt)).length;
        if (gpuReadCount !== lastGpuReadCount) {
          lastGpuReadCount = gpuReadCount;
          lastGpuReadChange = performance.now();
        }
      }
      gpuTimingCaptureWaitMs = +(performance.now() - gpuWaitStarted).toFixed(1);
    }
    const intervalsMs = timestamps.slice(1).map((tick, index) => +(tick.at - timestamps[index].at).toFixed(3));
    const sorted = [...intervalsMs].sort((a, b) => a - b);
    const quantile = p => sorted[Math.max(0, Math.ceil(p * sorted.length) - 1)] ?? null;
    const summarize = values => {
      const sortedValues = [...values].sort((a, b) => a - b);
      const pick = p => sortedValues[Math.max(0, Math.ceil(p * sortedValues.length) - 1)] ?? null;
      return { n: values.length, p50: pick(.5), p95: pick(.95), p99: pick(.99), max: pick(1) };
    };
    const rafCount = after.rafCallbacks - before.rafCallbacks;
    const submittedFrames = after.renderAllowed - before.renderAllowed;
    const gpuBusy = after.gpuBusy - before.gpuBusy;
    const submissionSamples = queueRecords.map(frame => ({
      frameIndex: frame.frameIndex,
      submittedAtMs: +frame.submittedAtMs.toFixed(3),
      workerStep: frame.workerStep,
      sampleOffsetMs: +(frame.submittedAtMs - startEpochMs).toFixed(3),
      completionRequestedAtMs: Number.isFinite(frame.completionRequestedAtMs)
        ? +frame.completionRequestedAtMs.toFixed(3) : null,
      completedAtMs: Number.isFinite(frame.completedAtMs) ? +frame.completedAtMs.toFixed(3) : null,
      queueCompletionMs: Number.isFinite(frame.completedAtMs)
        ? +(frame.completedAtMs - frame.submittedAtMs).toFixed(3) : null,
      completionError: frame.completionError ?? null,
    }));
    const submissionIntervalsMs = submissionSamples.slice(1).map((frame, index) =>
      +(frame.submittedAtMs - submissionSamples[index].submittedAtMs).toFixed(3));
    const queueCompletionMs = submissionSamples.flatMap(frame => frame.queueCompletionMs === null ? [] : [frame.queueCompletionMs]);
    const measuredFrameSamples = measuredFrames.map((frame, index) => {
      const queueFrame = submissionSamples[index];
      return {
        frame: frame.frame,
        step: frame.step,
        submittedAtMs: Number.isFinite(frame.submittedAt) ? +frame.submittedAt.toFixed(3) : null,
        queueSubmitDeltaMs: queueFrame ? +(queueFrame.submittedAtMs - frame.submittedAt).toFixed(3) : null,
        completedAtMs: Number.isFinite(frame.completedAt) ? +frame.completedAt.toFixed(3) : null,
        productSubmitToCompletionMs: Number.isFinite(frame.completedAt) && Number.isFinite(frame.submittedAt)
          ? +(frame.completedAt - frame.submittedAt).toFixed(3) : null,
        queueCallbackVsProductCompletionMs: queueFrame && Number.isFinite(frame.completedAt) && queueFrame.completedAtMs !== null
          ? +(queueFrame.completedAtMs - frame.completedAt).toFixed(3) : null,
        gpuFrameMs: Number.isFinite(frame.gpu?.frameMs) ? +frame.gpu.frameMs.toFixed(3) : null,
        gpuReadAtMs: Number.isFinite(frame.gpuReadAt) ? +frame.gpuReadAt.toFixed(3) : null,
        skippedGpuBusy: frame.skipped?.gpuBusy ?? null,
      };
    });
    const measurementGpuFrameMs = measuredFrameSamples.flatMap(frame => frame.gpuFrameMs === null ? [] : [frame.gpuFrameMs]);
    const productCompletionMs = measuredFrameSamples.flatMap(frame =>
      frame.productSubmitToCompletionMs === null ? [] : [frame.productSubmitToCompletionMs]);
    const queueProductCompletionDeltaMs = measuredFrameSamples.flatMap(frame =>
      frame.queueCallbackVsProductCompletionMs === null ? [] : [frame.queueCallbackVsProductCompletionMs]);
    const queueSubmitTimestampDeltaMs = measuredFrameSamples.flatMap(frame =>
      frame.queueSubmitDeltaMs === null ? [] : [Math.abs(frame.queueSubmitDeltaMs)]);
    return {
      label,
      sampleMs,
      elapsedMs: +elapsedMs.toFixed(1),
      productRafCallbacks: rafCount,
      productRafCallbacksPerSecond: +(rafCount * 1000 / elapsedMs).toFixed(2),
      samplerRafCallbacks: timestamps.length,
      productRafToSamplerCallbackDelta: rafCount - timestamps.length,
      samplerRafIntervalsMs: intervalsMs,
      samplerRafSamples: timestamps.map(tick => ({
        sampleOffsetMs: +(tick.at - start).toFixed(3),
        visible: tick.visible,
        focused: tick.focused,
      })),
      samplerRafSummary: { n: intervalsMs.length, p50: quantile(.5), p95: quantile(.95), p99: quantile(.99) },
      submittedFrames,
      submittedFramesPerSecond: +(submittedFrames * 1000 / elapsedMs).toFixed(2),
      successfulQueueSubmissions: submissionSamples.length,
      queueSubmissionCountMatchesRenderGate: submissionSamples.length === submittedFrames,
      queueSubmissionCapture: "First successful GPUQueue.submit after an allowed product canRender call; timestamps use performance.timeOrigin + performance.now().",
      queueSubmissionTimestampsMs: submissionSamples.map(frame => frame.sampleOffsetMs),
      queueSubmissionIntervalsMs: submissionIntervalsMs,
      queueSubmissionIntervalSummary: summarize(submissionIntervalsMs),
      queueCompletionMs,
      queueCompletionSummary: summarize(queueCompletionMs),
      queueCompletionCapturedCount: queueCompletionMs.length,
      queueSubmissionSamples: submissionSamples,
      completionCaptureWaitMs,
      measurementGpuTimingCaptureWaitMs: gpuTimingCaptureWaitMs,
      physicalPresentationTimestampsAvailable: false,
      sampleWindowState: {
        atStart: { visibilityState: before.visibilityState, focused: before.focused },
        atEnd: { visibilityState: after.visibilityState, focused: after.focused },
        events: state.windowEvents.slice(before.windowEventIndex, after.windowEventIndex),
      },
      skippedGpuBusy: gpuBusy,
      skippedGpuBusyPerSecond: +(gpuBusy * 1000 / elapsedMs).toFixed(2),
      engineMeasurementPresent: before.measurementFrames !== null,
      measurementFrameEntries: measuredFrames.length,
      measurementSkippedGpuBusySum: measuredFrames.reduce((sum, frame) => sum + frame.skipped.gpuBusy, 0),
      measurementFrameGpuBusyCounts: measuredFrames.map(frame => ({ frame: frame.frame, skippedGpuBusy: frame.skipped.gpuBusy })),
      counterConsistency: before.measurementFrames === null || measuredFrames.length === submittedFrames,
      measurementFrameSamples: measuredFrameSamples,
      measurementFrameSubmissionCountMatchesQueue: before.measurementFrames === null || measuredFrames.length === submissionSamples.length,
      measurementProductCompletionSummary: summarize(productCompletionMs),
      measurementProductCompletionCapturedCount: productCompletionMs.length,
      measurementQueueCallbackVsProductCompletionSummary: summarize(queueProductCompletionDeltaMs),
      measurementQueueSubmitTimestampDeltaSummary: summarize(queueSubmitTimestampDeltaMs),
      measurementGpuFrameMsSummary: summarize(measurementGpuFrameMs),
      measurementGpuFrameMsCount: measurementGpuFrameMs.length,
      measurementGpuFrameMsMissingCount: measuredFrames.length - measurementGpuFrameMs.length,
      visible: document.visibilityState === "visible",
      focused: document.hasFocus(),
      viewport: { width: innerWidth, height: innerHeight, dpr: devicePixelRatio },
      fixtureState: {
        startStep: before.step,
        endStep: after.step,
        startReport: before.report,
        endReport: after.report,
        quietStreakAtEnd: state.quietStreak,
        quietReachedAtEnd: state.quietReachedAt !== null,
      },
      inputObservations: state.inputObservations,
      liveEditsSent: state.liveEditsSent,
      replayCommands: state.replayCommands,
      firstCellRemoval: state.firstCellRemoval,
      firstBodyCreation: state.firstBodyCreation,
      firstRelease: state.firstRelease,
    };
  }, { label, sampleMs });
}

async function captureWholeScene(page, fixture, mode) {
  const endStep = fixture.maxStep;
  const snapshot = await page.evaluate(async ({ endStep, measurementMode, expectedEdits }) => {
    const state = window.__n11;
    const firstReport = state.firstStepReport;
    const endReport = state.fullSceneEndStepReport;
    if (!firstReport || firstReport.step !== 1)
      throw new Error(`Whole-scene capture has no step-1 report: ${JSON.stringify(firstReport)}`);
    if (!endReport || endReport.step !== endStep)
      throw new Error(`Whole-scene capture has no exact step-${endStep} report: ${JSON.stringify(endReport)}`);
    if (!Number.isInteger(state.fullSceneEndSubmissionFrameIndex))
      throw new Error(`Whole-scene capture has no successful product submission at step ${endStep}`);

    const selectQueueFrames = () => state.queueSubmissions.filter(frame =>
      frame.workerStep >= firstReport.step && frame.frameIndex <= state.fullSceneEndSubmissionFrameIndex);
    const timingWaitStarted = performance.now();
    const timingDeadline = timingWaitStarted + 1500;
    let timingWaitMs = 0;
    while (performance.now() < timingDeadline) {
      const sceneQueueFrames = selectQueueFrames();
      const allQueueCompleted = sceneQueueFrames.length > 0 && sceneQueueFrames.every(frame =>
        Number.isFinite(frame.completedAtMs) || Boolean(frame.completionError));
      const sceneProductFrames = measurementMode
        ? sceneQueueFrames.map(frame => window.__engineV2?.frames?.[frame.frameIndex - 1]) : [];
      const allProductCompleted = !measurementMode || (sceneProductFrames.length > 0 && sceneProductFrames.every(frame =>
        frame && Number.isFinite(frame.completedAt)));
      const hasTimestampQuery = measurementMode && window.__engineV2?.adapter?.timestampQuery === true;
      const allGpuRead = !hasTimestampQuery || sceneProductFrames.every(frame => frame && Number.isFinite(frame.gpuReadAt));
      if (allQueueCompleted && allProductCompleted && allGpuRead) break;
      await new Promise(resolve => setTimeout(resolve, 10));
    }
    timingWaitMs = +(performance.now() - timingWaitStarted).toFixed(1);

    const queueFrames = selectQueueFrames();
    const productFrames = queueFrames.map(frame => {
      const measured = measurementMode ? window.__engineV2?.frames?.[frame.frameIndex - 1] ?? null : null;
      return {
        frameIndex: frame.frameIndex,
        workerStep: frame.workerStep,
        submittedAtMs: +frame.submittedAtMs.toFixed(3),
        completionRequestedAtMs: Number.isFinite(frame.completionRequestedAtMs)
          ? +frame.completionRequestedAtMs.toFixed(3) : null,
        completedAtMs: Number.isFinite(frame.completedAtMs) ? +frame.completedAtMs.toFixed(3) : null,
        queueCompletionMs: Number.isFinite(frame.completedAtMs)
          ? +(frame.completedAtMs - frame.submittedAtMs).toFixed(3) : null,
        completionError: frame.completionError ?? null,
        productFrame: measured ? {
          frame: measured.frame,
          step: measured.step,
          submittedAtMs: Number.isFinite(measured.submittedAt) ? +measured.submittedAt.toFixed(3) : null,
          completedAtMs: Number.isFinite(measured.completedAt) ? +measured.completedAt.toFixed(3) : null,
          productSubmitToCompletionMs: Number.isFinite(measured.completedAt) && Number.isFinite(measured.submittedAt)
            ? +(measured.completedAt - measured.submittedAt).toFixed(3) : null,
          gpuFrameMs: Number.isFinite(measured.gpu?.frameMs) ? +measured.gpu.frameMs.toFixed(3) : null,
          gpuReadAtMs: Number.isFinite(measured.gpuReadAt) ? +measured.gpuReadAt.toFixed(3) : null,
          skippedGpuBusy: measured.skipped?.gpuBusy ?? null,
        } : null,
      };
    });
    let applicationIndex = 0;
    const inputApplications = state.inputObservations
      .filter(row => row.step >= firstReport.step && row.step <= endStep)
      .flatMap(row => row.workerAppliedEdits.map(kind => {
        const expected = expectedEdits[applicationIndex] ?? null;
        applicationIndex++;
        return {
          ordinal: applicationIndex,
          kind,
          workerStep: row.step,
          expectedTargetStep: expected?.step ?? null,
          stepDelta: expected ? row.step - expected.step : null,
          matchesExpected: Boolean(expected && expected.kind === kind && expected.step === row.step),
          expectedInputsAtWorkerStep: row.expectedInputs.map(input => input.step),
          removedCells: row.removedCells,
          newBodies: row.newBodies,
          releasedBodies: row.releasedBodies,
        };
      }));
    const endSubmission = state.queueSubmissions.find(frame =>
      frame.frameIndex === state.fullSceneEndSubmissionFrameIndex);
    const sceneWindowEvents = state.windowEvents.filter(event =>
      event.atMs >= firstReport.atMs && event.atMs <= endSubmission.submittedAtMs);
    const pageInputEventsInScene = state.pageInputEvents.filter(event =>
      event.atMs >= firstReport.atMs && event.atMs <= endSubmission.submittedAtMs);
    const externalEditMessagesInScene = state.externalEditMessages.filter(message =>
      message.atMs >= firstReport.atMs && message.atMs <= endSubmission.submittedAtMs);
    return {
      firstStepReport: firstReport,
      fixedEndStepReport: endReport,
      fixedEndStepSubmissionFrameIndex: state.fullSceneEndSubmissionFrameIndex,
      fixedEndStepSubmissionAtMs: endSubmission.submittedAtMs,
      queueSubmissionCount: state.queueSubmissions.length,
      queueFrames: productFrames,
      inputApplications,
      pageInputEventsInScene,
      allPageInputEvents: [...state.pageInputEvents],
      externalEditMessagesInScene,
      allExternalEditMessages: [...state.externalEditMessages],
      rafVisibility: {
        productCallbacks: state.fullSceneRafCallbacks,
        invisibleCallbacks: state.fullSceneInvisibleRafCallbacks,
        unfocusedCallbacks: state.fullSceneUnfocusedRafCallbacks,
      },
      windowEventsInScene: sceneWindowEvents,
      focusLossEventCount: sceneWindowEvents.filter(event => event.type === "blur").length,
      visibilityLossEventCount: sceneWindowEvents.filter(event =>
        event.type === "visibilitychange" && event.visibilityState !== "visible").length,
      documentAtCapture: { visibilityState: document.visibilityState, focused: document.hasFocus() },
      measurementMode,
      measurementTimingWaitMs: timingWaitMs,
      timestampQueryAvailable: window.__engineV2?.adapter?.timestampQuery ?? null,
    };
  }, { endStep, measurementMode: mode === "mit", expectedEdits: fixture.edits });

  const intervals = snapshot.queueFrames.slice(1).map((frame, index) =>
    +(frame.submittedAtMs - snapshot.queueFrames[index].submittedAtMs).toFixed(3));
  const queueCompletionMs = snapshot.queueFrames.flatMap(frame =>
    frame.queueCompletionMs === null ? [] : [frame.queueCompletionMs]);
  const queueCompletionMissingCount = snapshot.queueFrames.filter(frame => frame.queueCompletionMs === null).length;
  const queueCompletionErrorCount = snapshot.queueFrames.filter(frame => frame.completionError !== null).length;
  const measurementFrames = snapshot.queueFrames.flatMap(frame => frame.productFrame ? [frame.productFrame] : []);
  const productCompletionMs = measurementFrames.flatMap(frame =>
    frame.productSubmitToCompletionMs === null ? [] : [frame.productSubmitToCompletionMs]);
  const gpuFrameMs = measurementFrames.flatMap(frame => frame.gpuFrameMs === null ? [] : [frame.gpuFrameMs]);
  const frameStepMismatches = measurementFrames.filter(frame => {
    const queueFrame = snapshot.queueFrames.find(candidate => candidate.frameIndex === frame.frame);
    return !queueFrame || frame.step !== queueFrame.workerStep;
  });
  return {
    fixture: fixture.id,
    mode: mode === "mit" ? "measurement-on" : "measurement-off",
    startStep: snapshot.firstStepReport.step,
    endStep: snapshot.fixedEndStepReport.step,
    firstStepAtMs: snapshot.firstStepReport.atMs,
    endStepAtMs: snapshot.fixedEndStepReport.atMs,
    fixedEndStepSubmissionFrameIndex: snapshot.fixedEndStepSubmissionFrameIndex,
    fixedEndStepSubmissionAtMs: snapshot.fixedEndStepSubmissionAtMs,
    worldStepElapsedMs: +(snapshot.fixedEndStepReport.atMs - snapshot.firstStepReport.atMs).toFixed(3),
    expectedInputCount: fixture.edits.length,
    appliedInputCount: snapshot.inputApplications.length,
    inputApplications: snapshot.inputApplications,
    unexpectedPageInputEventCount: snapshot.pageInputEventsInScene.length,
    pageInputEvents: snapshot.pageInputEventsInScene,
    totalPageInputEventCountBeforeCapture: snapshot.allPageInputEvents.length,
    allPageInputEventsBeforeCapture: snapshot.allPageInputEvents,
    unexpectedExternalEditMessageCount: snapshot.externalEditMessagesInScene.length,
    externalEditMessages: snapshot.externalEditMessagesInScene,
    totalExternalEditMessageCountBeforeCapture: snapshot.allExternalEditMessages.length,
    allExternalEditMessagesBeforeCapture: snapshot.allExternalEditMessages,
    successfulQueueSubmissionCount: snapshot.queueFrames.length,
    queueSubmissionFrames: snapshot.queueFrames,
    queueSubmissionIntervalMs: intervals,
    queueSubmissionIntervalSummary: summarize(intervals),
    queueCompletionMs,
    queueCompletionSummary: summarize(queueCompletionMs),
    queueCompletionMissingCount,
    queueCompletionErrorCount,
    measurementFrameCount: measurementFrames.length,
    measurementProductSubmitToCompletionSummary: summarize(productCompletionMs),
    measurementGpuFrameMsSummary: summarize(gpuFrameMs),
    measurementGpuFrameMsMissingCount: mode === "mit" ? snapshot.queueFrames.length - gpuFrameMs.length : null,
    measurementFrameStepMismatchCount: frameStepMismatches.length,
    measurementFrameStepMismatches: frameStepMismatches,
    fullSceneRafVisibility: snapshot.rafVisibility,
    focusLossEventCount: snapshot.focusLossEventCount,
    visibilityLossEventCount: snapshot.visibilityLossEventCount,
    documentAtCapture: snapshot.documentAtCapture,
    windowEvents: snapshot.windowEventsInScene,
    timestampQueryAvailable: snapshot.timestampQueryAvailable,
    measurementTimingWaitMs: snapshot.measurementTimingWaitMs,
    physicalPresentationTimestampsAvailable: false,
    complete: snapshot.firstStepReport.step === 1 && snapshot.fixedEndStepReport.step === endStep &&
      snapshot.queueFrames.length > 1 && snapshot.inputApplications.length === fixture.edits.length &&
      snapshot.queueFrames.at(-1)?.workerStep === endStep &&
      snapshot.inputApplications.every(input => input.matchesExpected) &&
      snapshot.pageInputEventsInScene.length === 0 && snapshot.externalEditMessagesInScene.length === 0 &&
      snapshot.allPageInputEvents.length === 0 && snapshot.allExternalEditMessages.length === 0 &&
      queueCompletionMissingCount === 0 && queueCompletionErrorCount === 0 &&
      snapshot.focusLossEventCount === 0 && snapshot.visibilityLossEventCount === 0 &&
      snapshot.rafVisibility.invisibleCallbacks === 0 && snapshot.rafVisibility.unfocusedCallbacks === 0 &&
      snapshot.documentAtCapture.visibilityState === "visible" && snapshot.documentAtCapture.focused === true &&
      (mode !== "mit" || (measurementFrames.length === snapshot.queueFrames.length && frameStepMismatches.length === 0)),
  };
}

const record = {
  schema: "hestia-n11-bildtakt-modes-v4",
  status: "preflight",
  createdUtc: new Date().toISOString(),
  preview: { baseUrl: values["base-url"], commit },
  wasmIdentity: {
    servedUrl: null,
    commitFile: threadedWasmCommitPath,
    commitSha256: commitWasmSha256,
    servedHttpStatus: null,
    servedContentType: null,
    servedBytes: null,
    servedSha256: null,
    matchesCommit: null,
    checkedBeforeBrowserLaunch: true,
  },
  method: "Before launching Chrome, fetch the exact threaded-simd WASM URL from the selected preview and require its SHA-256 to match the file at the required commit. Then use visible installed Chrome, one browser window on one display for all runs. F1 and the fixed 120-edit hall-spheres schedule run on the product clock. In measurement-on, the worker applies scheduledEdits; in measurement-off, the harness sends identical live edit messages after each prior step report and records the worker step that actually applies each. Each fixed 1-second window records independent rAF callback intervals, timestamps immediately after successful product GPUQueue.submit calls, and observations of the product's existing onSubmittedWorkDone promise. Measurement-on also copies the existing engine frameMs query results and product completion callbacks. After the same run reaches its exact end-step submission (F1 600, hall-spheres 2400), capture the full-scene P95 of consecutive successful queue-submit intervals from step 1 through that first end-step frame, the corresponding measurement frameMs/completion timings, actual input applications, and per-product-RAF document visibility/focus counts. Trusted page inputs and any non-harness Worker edit post are captured and invalidate same-scene equivalence. GPU queue submission intervals are not physical display-present/scanout timestamps. A test-only response transform counts product RAF callbacks and leaves the canRender result unchanged. Post-input windows are called quiet only if bodyCount, movingBodies, activeBodies and all schutt-audit quiet fields are zero for 30 consecutive worker steps.",
  instrumentation: {
    rafLoop: null,
    canRenderExpression: null,
    rendererGate: "Count the unchanged canRender result; on true, capture the next successful GPUQueue.submit and observe its existing onSubmittedWorkDone promise.",
    frameTimestampSource: "performance.timeOrigin + performance.now() immediately after the successful native GPUQueue.submit returns.",
    gpuFrameMsSource: "Existing window.__engineV2.frames[].gpu.frameMs values in measurement-on only.",
    physicalPresentationTimestampsAvailable: false,
    foregroundCapture: "Per sample, page.bringToFront plus Win32 foreground/minimized/DWM-cloaked state before and after the sample, with document visibility/focus events and state on each independent RAF tick.",
    wholeSceneFrameP95Source: "P95 of consecutive successful queue-submit timestamps tagged from first worker step report through the first successful submission at the exact F1 step 600 or hall step 2400; measurement-on also copies matched product frameMs and completion timings. This is not a physical present/scanout P95.",
    wholeSceneVisibilitySource: "Counts document visibility and focus state in every instrumented product RAF from first step report through the first exact fixed-end-step submission; record trusted click/pointer/key/wheel/touch events and non-harness Worker edit messages separately.",
    rendererSourceFile: rendererSourcePath,
    rendererSourceSha256: createHash("sha256").update(rendererSource).digest("hex"),
    canRenderSourceExpression: canRenderSourceMatches[0][1].trim(),
    rendererSubmitAndCompletionPathVerified: rendererSubmitPathVerified,
    rendererFrameSubmitCountPerRender: rendererFrameSubmitCount,
    indexSourceFile: indexSourcePath,
    indexSourceSha256,
    productCanRenderToRenderPathVerified: true,
  },
  sampleMs,
  monitor: null,
  chromeProcesses: null,
  windowMarkers: [],
  runs: [],
  wholeSceneRuns: [],
};

async function persist() {
  await writeFile(output, `${JSON.stringify(record, null, 2)}\n`);
}

await persist();
try {
  const servedWasmUrl = new URL("/engine-v2/threaded-simd/hestia_core_bg.wasm", values["base-url"]);
  record.wasmIdentity.servedUrl = servedWasmUrl.href;
  const response = await fetch(servedWasmUrl, { cache: "no-store" });
  record.wasmIdentity.servedHttpStatus = response.status;
  record.wasmIdentity.servedContentType = response.headers.get("content-type");
  assert(response.ok, `Preview WASM request failed: HTTP ${response.status} ${response.statusText}`);
  const servedWasm = Buffer.from(await response.arrayBuffer());
  record.wasmIdentity.servedBytes = servedWasm.byteLength;
  record.wasmIdentity.servedSha256 = createHash("sha256").update(servedWasm).digest("hex");
  record.wasmIdentity.matchesCommit = record.wasmIdentity.servedSha256 === commitWasmSha256;
  await persist();
  assert.equal(record.wasmIdentity.matchesCommit, true,
    `Preview threaded-simd WASM SHA-256 ${record.wasmIdentity.servedSha256} does not match ${commit}:${threadedWasmCommitPath} (${commitWasmSha256})`);
  record.status = "in-progress";
  await persist();
} catch (error) {
  record.status = "preflight-failed";
  record.failure = error instanceof Error ? `${error.name}: ${error.message}` : String(error);
  await persist();
  throw error;
}

const browser = await chromium.launch({ channel: "chrome", headless: false,
  args: ["--force-high-performance-gpu", "--start-maximized"] });
try {
  const page = await browser.newPage({ viewport: null });
  let instrumentation;
  await page.route("**/assets/engine-v2-*.js", async route => {
    const response = await route.fetch();
    const transformed = instrumentEngineBundle(await response.text());
    instrumentation ??= transformed;
    record.instrumentation.rafLoop = transformed.rafLoop;
    record.instrumentation.canRenderExpression = transformed.canRenderExpression;
    await persist();
    await route.fulfill({ response, body: transformed.source });
  });
  await page.addInitScript(({ f1Edits, hallSphereEdits, quietFields }) => {
    const route = new URL(location.href).searchParams;
    const mode = route.get("n11-mode");
    if (mode === "ohne") {
      const get = URLSearchParams.prototype.get;
      let firstMeasureRead = true;
      URLSearchParams.prototype.get = function (key) {
        const value = get.call(this, key);
        if (key === "measure" && firstMeasureRead) {
          firstMeasureRead = false;
          this.delete("measure");
        }
        return value;
      };
    }

    window.__n11 = { rafCallbacks: 0, renderAllowed: 0, gpuBusy: 0, lastStep: 0,
      fullSceneRafCallbacks: 0, fullSceneInvisibleRafCallbacks: 0, fullSceneUnfocusedRafCallbacks: 0,
      fullSceneEndSubmissionFrameIndex: null,
      latestReport: null, quietStreak: 0, quietReachedAt: null, startMessage: null, fatal: null };
    const state = window.__n11;
    state.awaitingProductSubmit = false;
    state.queueSubmissions = [];
    state.windowEvents = [];
    state.pageInputEvents = [];
    state.externalEditMessages = [];
    state.queueCapture = { installed: false, error: null };
    const recordWindowEvent = type => state.windowEvents.push({
      type,
      atMs: performance.timeOrigin + performance.now(),
      visibilityState: document.visibilityState,
      focused: document.hasFocus(),
    });
    document.addEventListener("visibilitychange", () => recordWindowEvent("visibilitychange"));
    window.addEventListener("focus", () => recordWindowEvent("focus"));
    window.addEventListener("blur", () => recordWindowEvent("blur"));
    for (const type of ["pointerdown", "click", "keydown", "keyup", "wheel", "touchstart"]) {
      document.addEventListener(type, event => {
        if (!event.isTrusted) return;
        const target = event.target instanceof Element ? event.target : null;
        state.pageInputEvents.push({
          type,
          atMs: performance.timeOrigin + performance.now(),
          workerStep: state.lastStep,
          code: "code" in event ? event.code : null,
          button: "button" in event ? event.button : null,
          clientX: "clientX" in event ? event.clientX : null,
          clientY: "clientY" in event ? event.clientY : null,
          deltaX: "deltaX" in event ? event.deltaX : null,
          deltaY: "deltaY" in event ? event.deltaY : null,
          targetTag: target?.tagName ?? null,
          targetId: target?.id || null,
          targetClass: typeof target?.className === "string" ? target.className : null,
        });
      }, { capture: true });
    }
    const epochNow = () => performance.timeOrigin + performance.now();
    const queuePrototype = window.GPUQueue?.prototype;
    if (!queuePrototype) {
      state.queueCapture.error = "GPUQueue.prototype is unavailable";
    } else {
      const submitDescriptor = Object.getOwnPropertyDescriptor(queuePrototype, "submit");
      const completionDescriptor = Object.getOwnPropertyDescriptor(queuePrototype, "onSubmittedWorkDone");
      const originalSubmit = submitDescriptor?.value;
      const originalCompletion = completionDescriptor?.value;
      const submissionsByQueue = new WeakMap();
      let submitHookInstalled = false;
      let completionHookInstalled = false;
      try {
        if (typeof originalSubmit !== "function" || typeof originalCompletion !== "function")
          throw new Error("GPUQueue submit/completion methods are not patchable data properties");
        const instrumentedSubmit = function (...args) {
          const result = Reflect.apply(originalSubmit, this, args);
          if (state.awaitingProductSubmit) {
            const sample = { frameIndex: state.queueSubmissions.length + 1,
              submittedAtMs: epochNow(), workerStep: state.lastStep,
              completionRequestedAtMs: null, completedAtMs: null,
              completionObserverAttached: false, completionError: null };
            state.queueSubmissions.push(sample);
            if (state.lastStep === state.fullSceneEndStep && state.fullSceneEndSubmissionFrameIndex === null)
              state.fullSceneEndSubmissionFrameIndex = sample.frameIndex;
            const queueSamples = submissionsByQueue.get(this) ?? [];
            queueSamples.push(sample);
            submissionsByQueue.set(this, queueSamples);
            state.awaitingProductSubmit = false;
          }
          return result;
        };
        const instrumentedCompletion = function (...args) {
          const promise = Reflect.apply(originalCompletion, this, args);
          const queueSamples = submissionsByQueue.get(this) ?? [];
          let sample = null;
          for (let index = queueSamples.length - 1; index >= 0; index--) {
            if (!queueSamples[index].completionObserverAttached) {
              sample = queueSamples[index];
              break;
            }
          }
          if (sample) {
            sample.completionObserverAttached = true;
            sample.completionRequestedAtMs = epochNow();
            promise.then(() => queueMicrotask(() => { sample.completedAtMs = epochNow(); }),
              error => { sample.completionError = String(error); });
          }
          return promise;
        };
        Object.defineProperty(queuePrototype, "submit", { ...submitDescriptor, value: instrumentedSubmit });
        submitHookInstalled = true;
        Object.defineProperty(queuePrototype, "onSubmittedWorkDone", { ...completionDescriptor, value: instrumentedCompletion });
        completionHookInstalled = true;
        state.queueCapture = { installed: true, source: "successful GPUQueue.submit after the product canRender gate; observe the existing onSubmittedWorkDone promise" };
      } catch (error) {
        if (completionHookInstalled) Object.defineProperty(queuePrototype, "onSubmittedWorkDone", completionDescriptor);
        if (submitHookInstalled) Object.defineProperty(queuePrototype, "submit", submitDescriptor);
        state.queueCapture.error = String(error);
      }
    }
    const quiet = report => report.looseHistoryPending !== true && report.bodyCount === 0 && report.movingBodies === 0 &&
      quietFields.every(field => report[field] === 0);
    const fixture = route.get("engineV2") === "stadtblock" ? "F1" : "hall-spheres";
    state.fixture = fixture;
    state.fullSceneEndStep = fixture === "F1" ? 600 : 2400;
    state.firstStepReport = null;
    state.fullSceneEndStepReport = null;
    const edits = fixture === "F1" ? f1Edits : hallSphereEdits;
    const stateHashStep = fixture === "F1" ? 600 : 1800;
    state.liveEditsSent = [];
    state.inputObservations = [];
    state.replayCommands = null;
    state.firstCellRemoval = null;
    state.firstBodyCreation = null;
    state.firstRelease = null;
    const NativeWorker = window.Worker;
    window.Worker = class extends NativeWorker {
      constructor(...args) {
        super(...args);
        let acceptsStart = false;
        let nextLiveEditIndex = 0;
        const post = this.postMessage.bind(this);
        const sendLiveEditsForStep = step => {
          if (mode !== "ohne" || !acceptsStart) return;
          while (edits[nextLiveEditIndex]?.step <= step) {
            const edit = edits[nextLiveEditIndex++];
            post({ type: "edit", ...edit });
            state.liveEditsSent.push({ ...edit, sentAfterStep: state.lastStep, requestedForStep: step });
          }
        };
        this.addEventListener("message", ({ data }) => {
          if (data.type === "error" && !data.coreStart) state.fatal = data.message;
          if (data.type === "ready") return;
          if (data.type !== "step") return;
          const reportAtMs = epochNow();
          if (state.firstStepReport === null) state.firstStepReport = { step: data.report.step, atMs: reportAtMs };
          if (data.report.step === state.fullSceneEndStep)
            state.fullSceneEndStepReport = { step: data.report.step, atMs: reportAtMs };
          state.lastStep = data.report.step;
          if (data.report.replay?.commands) state.replayCommands = data.report.replay.commands;
          state.latestReport = {
            step: data.report.step,
            movingBodies: data.report.movingBodies,
            activeBodies: data.report.activeBodies,
            bodyCount: data.report.bodyCount,
            looseActiveCells: data.report.looseActiveCells,
            particleCells: data.report.particleCells,
            flightPackets: data.report.flightPackets,
            editsWaiting: data.report.editsWaiting,
            editsInProgress: data.report.editsInProgress,
            returnWorkUnits: data.report.returnWorkUnits,
          };
          const expectedInputs = edits.filter(edit => edit.step === data.report.step);
          if (expectedInputs.length || data.edits.length) {
            state.inputObservations.push({
              step: data.report.step,
              expectedInputs,
              workerAppliedEdits: data.edits,
              removedCells: data.report.removedCells,
              directRemovedCellsTotal: data.report.directRemovedCellsTotal ?? null,
              newBodies: data.report.newBodies,
              releasedBodies: data.report.releasedBodies,
              bodyCount: data.report.bodyCount,
              movingBodies: data.report.movingBodies,
              activeBodies: data.report.activeBodies,
              changes: {
                blocks: data.changes.blockKeys.length / 3,
                createdBodyIds: data.changes.bodyIds.length,
                removedBodyIds: data.changes.removedIds.length,
                particleFragments: data.changes.particleCellCounts.length,
              },
            });
          }
          const event = {
            step: data.report.step,
            removedCells: data.report.removedCells,
            directRemovedCellsTotal: data.report.directRemovedCellsTotal ?? null,
            newBodies: data.report.newBodies,
            releasedBodies: data.report.releasedBodies,
            bodyCount: data.report.bodyCount,
          };
          if (state.firstCellRemoval === null && data.report.removedCells > 0) state.firstCellRemoval = event;
          if (state.firstBodyCreation === null && data.report.newBodies > 0) state.firstBodyCreation = event;
          if (state.firstRelease === null && data.report.releasedBodies > 0) state.firstRelease = event;
          if (quiet(data.report)) {
            state.quietStreak++;
            if (state.quietStreak >= 30 && state.quietReachedAt === null)
              state.quietReachedAt = data.report.step - 29;
          } else {
            state.quietStreak = 0;
            state.quietReachedAt = null;
          }
          sendLiveEditsForStep(data.report.step + 1);
        });
        this.postMessage = (message, ...transfer) => {
          if (message?.type === "edit") state.externalEditMessages.push({
            atMs: epochNow(),
            observedAfterStep: state.lastStep,
            requestedStep: message.step ?? null,
            kind: message.kind ?? null,
            cell: message.cell ?? null,
          });
          const isStart = message?.type === "start" && message.wasmUrl;
          if (isStart) {
            acceptsStart = true;
            if (mode === "mit") {
              message = { ...message, scheduledEdits: edits, stateHashStep, manualSteps: false };
            } else {
              message = { ...message, manualSteps: false };
              delete message.scheduledEdits;
              delete message.stateHashStep;
            }
            state.startMessage = {
              measure: message.measure,
              terrain: message.terrain,
              haufenCount: message.haufenCount,
              scheduledEditCount: message.scheduledEdits?.length ?? 0,
              stateHashStep: message.stateHashStep ?? null,
              manualSteps: message.manualSteps,
              inputInjection: mode === "mit" ? "worker-scheduledEdits" : "live-edit-after-prior-step-report",
            };
          }
          const result = post(message, ...transfer);
          if (isStart) sendLiveEditsForStep(1);
          return result;
        };
      }
    };
  }, { f1Edits, hallSphereEdits, quietFields });

  const cdp = await browser.newBrowserCDPSession();
  const { processInfo } = await cdp.send("SystemInfo.getProcessInfo");
  const browserProcess = processInfo.find(({ type }) => type === "browser");
  assert(browserProcess, "Chrome CDP did not report a browser PID");
  record.chromeProcesses = processInfo;

  for (const fixture of fixtures) {
    for (const mode of modes) {
      const url = new URL("/", values["base-url"]);
      url.search = new URLSearchParams({ ...fixture.query, measure: "1", simd: "1", kernThreads: "6",
        "n11-mode": mode }).toString();
      console.log(JSON.stringify({ event: "run-start", fixture: fixture.id, mode, url: url.href }));
      await page.goto(url.href);
      await page.bringToFront();
      await page.waitForFunction(() => window.__n11?.startMessage || window.__n11?.fatal, undefined,
        { timeout: 30000 });
      await page.waitForFunction(() => {
        const root = document.querySelector("main.sprengplatz");
        return root?.dataset.state === "ready" || root?.dataset.state === "error";
      }, undefined, { timeout: 30000 });

      const runtime = await page.evaluate(async () => {
        const adapter = await navigator.gpu?.requestAdapter({ powerPreference: "high-performance" });
        const canvas = document.createElement("canvas");
        const gl = canvas.getContext("webgl2") || canvas.getContext("webgl");
        const debug = gl?.getExtension("WEBGL_debug_renderer_info");
        return {
          title: document.title,
          url: location.href,
          visible: document.visibilityState === "visible",
          focused: document.hasFocus(),
          engineMeasurementPresent: Boolean(window.__engineV2),
          workerStart: window.__n11.startMessage,
          measurementQueueLimit: window.__engineV2?.queueLimit ?? null,
          measurementTimestampQueryAvailable: window.__engineV2?.adapter?.timestampQuery ?? null,
          fatal: window.__n11.fatal || window.__engineV2?.fatal,
          screen: { width: screen.width, height: screen.height, dpr: devicePixelRatio },
          browser: navigator.userAgent,
          webgpu: adapter ? { vendor: adapter.info.vendor, architecture: adapter.info.architecture,
            isFallbackAdapter: adapter.info.isFallbackAdapter } : null,
          queueCapture: window.__n11.queueCapture,
          webglRenderer: debug ? gl.getParameter(debug.UNMASKED_RENDERER_WEBGL) : null,
        };
      });
      assert.equal(runtime.fatal, undefined, `${fixture.id}/${mode} failed to start: ${runtime.fatal}`);
      assert.equal(runtime.engineMeasurementPresent, mode === "mit",
        `${fixture.id}/${mode} measurement-mode state did not match the requested mode`);
      assert.equal(runtime.workerStart?.measure, mode === "mit",
        `${fixture.id}/${mode} worker measurement state did not match the requested mode`);
      assert.equal(runtime.queueCapture?.installed, true,
        `${fixture.id}/${mode} WebGPU queue timestamp capture was not installed: ${runtime.queueCapture?.error ?? "unknown error"}`);
      assert.equal(runtime.webglRenderer?.includes("RX 7900 XTX"), true,
        `${fixture.id}/${mode} Chrome is not rendering on the RX 7900 XTX`);
      assert(runtime.visible && runtime.focused, `${fixture.id}/${mode} Chrome is not visible and focused`);

      const conditions = [
        { role: "active", step: fixture.activeStep },
        { role: "post-input", step: fixture.quietAfterStep },
      ];
      for (const condition of conditions) {
        await page.waitForFunction(({ step }) => {
          const state = window.__n11;
          if (state?.fatal || window.__engineV2?.fatal) throw new Error(state?.fatal || window.__engineV2.fatal);
          return state.lastStep >= step;
        }, condition, { timeout: 360000, polling: 100 });
        const quietReady = condition.role === "post-input" && await page.evaluate(({ step }) =>
          window.__n11.lastStep >= step && window.__n11.quietStreak >= 30, condition);
        const label = `${fixture.id}-${mode}-${condition.role}`;
        const titleMarker = `N11-${fixture.id}-${mode}-${condition.role}-${Date.now()}`;
        await page.evaluate(title => { document.title = title; }, titleMarker);
        await page.bringToFront();
        await page.waitForTimeout(100);
        const nativeWindowBefore = summarizeWindowProbe(probeWindowMonitor(titleMarker, browserProcess.id));
        const documentWindowBefore = await page.evaluate(() => ({
          visibilityState: document.visibilityState,
          focused: document.hasFocus(),
        }));
        const beforeMarker = { fixture: fixture.id, mode, role: condition.role, titleMarker, phase: "before",
          native: nativeWindowBefore, document: documentWindowBefore };
        record.windowMarkers.push(beforeMarker);
        await persist();
        assert(nativeWindowBefore.windowVisible && !nativeWindowBefore.windowMinimized &&
          nativeWindowBefore.windowIsForeground && nativeWindowBefore.windowCloaked === false,
        `${label} Chrome HWND is not a visible, foreground, uncloaked window before sampling`);
        assert.equal(documentWindowBefore.visibilityState, "visible", `${label} document is not visible before sampling`);
        assert.equal(documentWindowBefore.focused, true, `${label} document is not focused before sampling`);
        const observation = await sample(page, label);
        const nativeWindowAfter = summarizeWindowProbe(probeWindowMonitor(titleMarker, browserProcess.id));
        const afterMarker = { fixture: fixture.id, mode, role: condition.role, titleMarker, phase: "after",
          native: nativeWindowAfter, document: observation.sampleWindowState.atEnd };
        record.windowMarkers.push(afterMarker);
        await persist();
        observation.windowState = {
          titleMarker,
          before: beforeMarker,
          after: afterMarker,
          foregroundStable: nativeWindowBefore.windowIsForeground && nativeWindowAfter.windowIsForeground,
          visibilityStable: documentWindowBefore.visibilityState === "visible" &&
            observation.sampleWindowState.atEnd.visibilityState === "visible",
          focusStable: documentWindowBefore.focused && observation.sampleWindowState.atEnd.focused,
          allSamplerRafCallbacksVisibleAndFocused: observation.samplerRafSamples.every(tick => tick.visible && tick.focused),
        };
        const sampleWindowValid = nativeWindowAfter.windowVisible && !nativeWindowAfter.windowMinimized &&
          nativeWindowAfter.windowIsForeground && nativeWindowAfter.windowCloaked === false &&
          observation.windowState.visibilityStable && observation.windowState.focusStable &&
          observation.windowState.allSamplerRafCallbacksVisibleAndFocused &&
          !observation.sampleWindowState.events.some(event => event.type === "blur" ||
            (event.type === "visibilitychange" && event.visibilityState !== "visible"));
        assert.equal(observation.queueSubmissionCountMatchesRenderGate, true,
          `${fixture.id}/${mode}/${condition.role} has ${observation.submittedFrames} allowed render gates but ${observation.successfulQueueSubmissions} captured queue submissions`);
        assert.equal(observation.queueCompletionCapturedCount, observation.successfulQueueSubmissions,
          `${fixture.id}/${mode}/${condition.role} is missing existing queue completion callbacks`);
        if (mode === "mit") {
          assert.equal(observation.measurementFrameSubmissionCountMatchesQueue, true,
            `${fixture.id}/${mode}/${condition.role} measurement frames do not match captured queue submissions`);
          assert.equal(observation.measurementProductCompletionCapturedCount, observation.measurementFrameEntries,
            `${fixture.id}/${mode}/${condition.role} is missing product frame completion callbacks`);
          assert.equal(observation.measurementQueueSubmitTimestampDeltaSummary.n, observation.measurementFrameEntries,
            `${fixture.id}/${mode}/${condition.role} is missing queue-to-product submit timestamp pairs`);
          assert(observation.measurementQueueSubmitTimestampDeltaSummary.max !== null &&
            observation.measurementQueueSubmitTimestampDeltaSummary.max <= 1,
            `${fixture.id}/${mode}/${condition.role} queue and product submit timestamps differ by more than 1 ms`);
        }
        const run = {
          fixture: fixture.id,
          mode: mode === "mit" ? "measurement-on" : "measurement-off",
          modeQuery: mode,
          windowRole: condition.role,
          targetStep: condition.step,
          quietCriteria: "Only confirmed with bodyCount=0, movingBodies=0, activeBodies=0 and all schutt-audit quietFields zero for 30 consecutive product worker steps.",
          quietCriteriaMetBeforeSample: condition.role === "post-input" ? Boolean(quietReady) : null,
          classification: condition.role === "active" ? "active-window-at-fixed-step" : quietReady ? "quiet-confirmed" :
            observation.fixtureState.startReport?.movingBodies > 0 || observation.fixtureState.startReport?.activeBodies > 0
              ? "post-input-still-active" : observation.fixtureState.startReport?.bodyCount > 0
                ? "post-input-settled-bodies-remain" : "post-input-quiet-not-proven",
          sampleWindowValid,
          runtime,
          observation,
        };
        record.runs.push(run);
        await persist();
        console.log(JSON.stringify({ event: "sample-complete", fixture: fixture.id, mode, role: condition.role,
          step: observation.fixtureState.startStep, rAFps: observation.productRafCallbacksPerSecond,
          submittedFps: observation.submittedFramesPerSecond, gpuBusy: observation.skippedGpuBusy,
          renderSubmitIntervalP95Ms: observation.queueSubmissionIntervalSummary.p95,
          submitToCompletionP95Ms: observation.queueCompletionSummary.p95,
          gpuFrameP95Ms: observation.measurementGpuFrameMsSummary.p95,
          windowValid: sampleWindowValid,
          classification: run.classification }));
      }
      const wholeScene = await captureWholeScene(page, fixture, mode);
      wholeScene.shortWindowsValid = record.runs.filter(run => run.fixture === fixture.id && run.modeQuery === mode)
        .every(run => run.sampleWindowValid);
      record.wholeSceneRuns.push(wholeScene);
      await persist();
      console.log(JSON.stringify({ event: "whole-scene-complete", fixture: fixture.id, mode,
        steps: `${wholeScene.startStep}-${wholeScene.endStep}`,
        inputs: `${wholeScene.appliedInputCount}/${wholeScene.expectedInputCount}`,
        submissions: wholeScene.successfulQueueSubmissionCount,
        submitIntervalP95Ms: wholeScene.queueSubmissionIntervalSummary.p95,
        gpuFrameP95Ms: wholeScene.measurementGpuFrameMsSummary.p95,
        shortWindowsValid: wholeScene.shortWindowsValid,
        complete: wholeScene.complete }));
    }
  }

  function appliedInputs(run, expected) {
    const observations = run?.observation.inputObservations ?? [];
    let cursor = 0;
    return expected.map(target => {
      const index = observations.findIndex((row, rowIndex) => rowIndex >= cursor &&
        row.workerAppliedEdits.includes(target.kind));
      if (index < 0) return { targetStep: target.step, kind: target.kind, appliedStep: null };
      cursor = index + 1;
      const row = observations[index];
      const live = run.mode === "measurement-off"
        ? run.observation.liveEditsSent.find(edit => edit.step === target.step) : null;
      return {
        targetStep: target.step,
        kind: target.kind,
        cell: target.cell,
        appliedStep: row.step,
        stepDelta: row.step - target.step,
        workerAppliedEdits: row.workerAppliedEdits,
        removedCells: row.removedCells,
        directRemovedCellsTotal: row.directRemovedCellsTotal,
        newBodies: row.newBodies,
        releasedBodies: row.releasedBodies,
        createdBodyIds: row.changes.createdBodyIds,
        liveCommand: live,
      };
    });
  }

  record.comparisons = fixtures.map(fixture => {
    const expected = fixture.edits;
    const onRun = record.runs.find(run => run.fixture === fixture.id && run.mode === "measurement-on" &&
      run.windowRole === "post-input");
    const offRun = record.runs.find(run => run.fixture === fixture.id && run.mode === "measurement-off" &&
      run.windowRole === "post-input");
    const onInputs = appliedInputs(onRun, expected);
    const offInputs = appliedInputs(offRun, expected);
    return {
      fixture: fixture.id,
      expectedInputCount: expected.length,
      measurementOn: {
        appliedCount: onInputs.filter(input => input.appliedStep !== null).length,
        inputs: onInputs,
        firstCellRemoval: onRun?.observation.firstCellRemoval ?? null,
        firstBodyCreation: onRun?.observation.firstBodyCreation ?? null,
        firstRelease: onRun?.observation.firstRelease ?? null,
        replayCommands: onRun?.observation.replayCommands ?? null,
      },
      measurementOff: {
        appliedCount: offInputs.filter(input => input.appliedStep !== null).length,
        inputs: offInputs,
        liveEditsSent: offRun?.observation.liveEditsSent ?? [],
        firstCellRemoval: offRun?.observation.firstCellRemoval ?? null,
        firstBodyCreation: offRun?.observation.firstBodyCreation ?? null,
        firstRelease: offRun?.observation.firstRelease ?? null,
      },
      comparedToMeasurementOn: {
        inputStepsMatch: onInputs.length === offInputs.length && onInputs.every((input, index) =>
          input.appliedStep !== null && input.appliedStep === offInputs[index]?.appliedStep),
        removedCellsMatchAtAppliedSteps: onInputs.length === offInputs.length && onInputs.every((input, index) =>
          input.removedCells === offInputs[index]?.removedCells),
      },
    };
  });

  const titleMarker = `N11-Bildtakt-${Date.now()}`;
  await page.evaluate(title => { document.title = title; }, titleMarker);
  await page.bringToFront();
  await page.waitForTimeout(250);
  record.instrumentation = {
    rafLoop: instrumentation?.rafLoop ?? null,
    canRenderExpression: instrumentation?.canRenderExpression ?? null,
    rendererGate: "The transform counts results of the existing canRender expression and leaves its value unchanged.",
  };
  record.monitor = probeWindowMonitor(titleMarker, browserProcess.id);
  assert.equal(record.monitor.pid, browserProcess.id,
    "The matched visible HWND belongs to a different process than the CDP browser PID");
  record.status = "complete";
  await persist();
  console.log(JSON.stringify({ event: "complete", output, monitor: record.monitor,
    runs: record.runs.map(({ fixture, mode, windowRole, quietReachedBeforeSample, observation }) => ({
      fixture, mode, windowRole, quietReachedBeforeSample, step: observation.fixtureState.startStep,
      rAFps: observation.productRafCallbacksPerSecond, submittedFps: observation.submittedFramesPerSecond,
      skippedGpuBusy: observation.skippedGpuBusy, measurementFrameEntries: observation.measurementFrameEntries,
      measurementSkippedGpuBusySum: observation.measurementSkippedGpuBusySum,
    })) }, null, 2));
} catch (error) {
  record.status = "failed";
  record.failure = error instanceof Error ? `${error.name}: ${error.message}` : String(error);
  await persist();
  throw error;
} finally {
  await browser.close();
}
