import assert from "node:assert/strict";

const scenarios = [
  ...["halle", "turm"].flatMap(kind => ["", "20"].map(fps => ({ kind, fps }))),
  { kind: "haufen", count: 800, fps: "" },
  { kind: "repeat-sphere", fps: "" },
];

export const defaultGpuLoad = { rtx: 23000, arc: 10300 };

export function gpuLoadCases(gpu, gpuLoad, queueLimit = 1) {
  return ["grenade", "haufen"].map(kind => ({
    label: `${gpu}-${kind}-gpu-load`, gpu, kind, count: kind === "haufen" ? 200 : undefined,
    gpuLoad, queueLimit, simd: 1, fps: "", present: "standard", steps: kind === "haufen" ? 1800 : 600,
  }));
}

const cases = ["rtx", "arc"].flatMap(gpu => [
  ...scenarios.map(scenario => {
    const { kind, count, fps } = scenario;
    const label = [gpu, kind, count, fps || "uncapped"].filter(Boolean).join("-");
    return { ...scenario, label, gpu, simd: 1, present: fps ? "default" : "standard" };
  }),
  ...gpuLoadCases(gpu, defaultGpuLoad[gpu]),
]);

export function casesInRound(repeat) {
  // As in the core spike, use a coprime stride and shift the starting case each round.
  return cases.map((_, position) => cases[(7 * position + repeat - 1) % cases.length]);
}

function metrics({ worst60, editStepToImage, shownSteps, debris, ...result }) {
  return {
    changedPixels: result.changedPixels,
    meanMs: result.meanMs,
    above16_7: result.above16_7,
    longestMs: result.longestMs,
    worst60MeanMs: worst60?.meanMs,
    worst60Above16_7: worst60?.above16_7,
    worst60LongestMs: worst60?.longestMs,
    movingBodiesPeak: result.movingBodiesPeak,
    observedStepsPerSecond: result.observedStepsPerSecond,
    idleRafHz: result.idleRafHz,
    cpuFrameIntervalP50Ms: result.cpuFrameIntervalP50Ms,
    gpuFrameP95Ms: result.gpuFrameP95Ms,
    gpuFrameMaxMs: result.gpuFrameMaxMs,
    gpuRasterP95Ms: result.gpuRasterP95Ms,
    gpuLightP95Ms: result.gpuLightP95Ms,
    gpuLightMaxMs: result.gpuLightMaxMs,
    gpuComposeP95Ms: result.gpuComposeP95Ms,
    editToSubmitMs: editStepToImage?.toSubmitMs,
    editToDoneMs: editStepToImage?.toDoneMs,
    framesToSubmit: editStepToImage?.framesToSubmit,
    targetSlotsToSubmit: editStepToImage?.targetSlotsToSubmit,
    displayFps: result.displayFps,
    minSubmittedSceneFps: result.minSubmittedSceneFps,
    completedFps: result.completedFps,
    minCompletedSceneFps: result.minCompletedSceneFps,
    largestCompletedGapMs: result.largestCompletedGapMs,
    completedGapsOver100Ms: result.completedGapsOver100Ms,
    gpuSceneBusyPercent: result.gpuSceneBusyPercent,
    gpuLoadP50Ms: result.gpuLoadP50Ms,
    gpuLoadP95Ms: result.gpuLoadP95Ms,
    changedStepsCompleted: result.visibility.totalChanges,
    changedStepsBeyondTwoFrames: result.visibility.changesBeyondTwoFrames,
    maxFramesToCompletion: result.visibility.maxFramesToCompletion,
    cpuFrameIntervalP95Ms: result.cpuFrameIntervalP95Ms,
    cpuFrameIntervalMaxMs: result.cpuFrameIntervalMaxMs,
    targetSceneIntervalMs: result.targetSceneIntervalMs,
    sceneGapsOverTwoIntervals: result.sceneGapsOverTwoIntervals,
    timeScaleMin: result.timeScaleMin,
    timeScaleMean: result.timeScaleMean,
    belowTimeScaleFloorSeconds: result.belowTimeScaleFloorSeconds,
    activeBodiesPeak: result.activeBodiesPeak,
    spawnedHaufenBodies: result.spawnedHaufenBodies,
    particles: result.particles,
    returnedBodies: result.returnedBodies,
    escapedOverWall: result.escapedOverWall,
    escapedThroughWall: result.escapedThroughWall,
    escapedThroughFloor: result.escapedThroughFloor,
    haufenHeightPeakM: result.haufenHeightPeakM,
    firstOverBudgetMovingBodies: result.movingBodies?.firstOverBudget?.count,
    minOverBudgetMovingBodies: result.movingBodies?.minOverBudgetCount,
    releasedBodies: result.release?.bodies,
    releaseSteps: result.release?.steps,
    releaseMs: result.release?.wallMs,
    releaseLongestStepMs: result.release?.longestStepMs,
    realTimeRecoveredAfterMs: result.recovery?.afterMs,
    settledAfterMs: result.settled ? result.durationMs : undefined,
    impactTerrainCells: result.damage?.terrainCells,
    impactBodyCells: result.damage?.bodyCells,
    impactBodyFragments: result.damage?.bodyFragments,
    maxCellBalanceError: result.balance?.maxCellError,
    maxMassBalanceErrorKg: result.balance?.maxMassErrorKg,
    physicsBodiesPeak: debris.peakBodies,
    physicsBodiesAtEnd: debris.bodiesAtEnd,
    awakeBodiesAtEnd: debris.awakeAtEnd,
    waitingFragmentsAtEnd: debris.queuedAtEnd,
    longestFragmentWaitSteps: debris.maxWaitSteps,
    completedMaxWaitSteps: debris.completedMaxWaitSteps,
    completedMeanWaitSteps: debris.completedMeanWaitSteps,
    oldestQueuedWaitStepsAtEnd: debris.oldestQueuedWaitStepsAtEnd,
    peakOldestQueuedWaitSteps: debris.peakOldestQueuedWaitSteps,
    overloadParticleFragments: debris.overloadParticleFragments,
    overloadParticleSteps: debris.overloadParticleSteps,
    escapedDebrisBodies: debris.escapedDebrisBodies,
    escapedDebrisCells: debris.escapedDebrisCells,
    returnTransfers: debris.returnTransfers.length,
    returnedCellsBeforeRasterization: debris.returnStats.beforeCells,
    returnedMassBeforeRasterizationKg: debris.returnStats.beforeMassKg,
    terrainReturnedBodies: debris.returnStats.terrainBodies,
    terrainReturnedCells: debris.returnStats.terrainCells,
    terrainReturnedMassKg: debris.returnStats.terrainMassKg,
    particleReturnedCells: debris.returnStats.particleCells,
    particleReturnedMassKg: debris.returnStats.particleMassKg,
    returnLostCells: debris.returnStats.lostCells,
    returnGainedCells: debris.returnStats.gainedCells,
    returnLostMassKg: debris.returnStats.lostMassKg,
    returnGainedMassKg: debris.returnStats.gainedMassKg,
    maxReturnCellDeviation: debris.returnStats.maxCellDeviation,
    meanReturnCellDeviation: debris.returnStats.meanCellDeviation,
    maxReturnMassDeviationKg: debris.returnStats.maxMassDeviationKg,
    meanReturnMassDeviationKg: debris.returnStats.meanMassDeviationKg,
    terrainReturnRate: result.repeatedSpheres?.terrainReturnRate,
    shownStepCount: shownSteps.count,
    shownStepToSubmitP95Ms: shownSteps.submitP95Ms,
    shownStepToDoneP95Ms: shownSteps.doneP95Ms,
  };
}

function range(values) {
  const sorted = values.filter(Number.isFinite).toSorted((a, b) => a - b);
  if (!sorted.length) return { median: null, min: null, max: null, samples: 0 };
  const middle = Math.floor(sorted.length / 2);
  const median = sorted.length % 2 ? sorted[middle] : (sorted[middle - 1] + sorted[middle]) / 2;
  return { median, min: sorted[0], max: sorted.at(-1), samples: sorted.length };
}

export function summarizeCases(runs, repeats) {
  return cases.map(metadata => {
    const group = runs.filter(item => item.label === metadata.label);
    assert.equal(new Set(group.map(item => item.repeat)).size, repeats, `Missing repeats: ${metadata.label}`);
    assert.equal(group.length, repeats, `Duplicate repeats: ${metadata.label}`);
    const all = group.map(item => metrics(item.result));
    const passes = metadata.kind === "repeat-sphere"
      ? item => Object.values(item.result.repeatedSpheres.acceptance).every(Boolean)
      : metadata.gpuLoad ? item => item.result.visibility.withinTwoCompletedFrames : undefined;
    const acceptance = passes ? { passedRepeats: group.filter(passes).length, totalRepeats: group.length } : undefined;
    return { ...metadata, ...(metadata.gpuLoad ? { gpuLoad: group[0].gpuLoad, queueLimit: group[0].queueLimit } : {}),
      acceptance,
      metrics: Object.fromEntries(Object.keys(all[0]).map(key => [key, range(all.map(item => item[key]))])) };
  });
}

function describeChanges(baseline, comparison) {
  const percent = (before, after) => Number.isFinite(before) && before > 0 && Number.isFinite(after)
    ? 100 * (after / before - 1) : null;
  return {
    meanChangePercent: percent(baseline.meanMs, comparison.meanMs),
    worst60ChangePercent: percent(baseline.worst60MeanMs, comparison.worst60MeanMs),
    longestChangePercent: percent(baseline.longestMs, comparison.longestMs),
    above16_7Change: comparison.above16_7 - baseline.above16_7,
  };
}

function compare(rows) {
  return rows.filter(row => row.fps === "20").map(row => {
    const { gpu, kind } = row;
    const baseline = rows.find(item => item.gpu === gpu && item.kind === kind && !item.workBudgetMs && !item.fps);
    assert(baseline, `Missing comparison for ${gpu}, ${kind}`);
    return { gpu, kind, present: row.present, ...describeChanges(baseline.metrics, row.metrics) };
  });
}

export function throttlePairs(round) {
  return compare(round.map(item => ({ ...item, metrics: metrics(item.result) })));
}

export function compareMedians(summaries) {
  const rows = summaries.map(row => ({ ...row,
    metrics: Object.fromEntries(Object.entries(row.metrics).map(([key, stats]) => [key, stats.median])) }));
  return { throttle: compare(rows) };
}
