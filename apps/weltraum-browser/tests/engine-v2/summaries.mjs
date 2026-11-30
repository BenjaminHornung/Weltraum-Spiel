import assert from "node:assert/strict";

const scenarios = ["halle", "turm", "platte", "haus", "haus-unbeschaedigt", "haus-wandloch", "sprengplatz-unberuehrt", "repeat-sphere"];
const requiredRestCases = new Set(["haus-unbeschaedigt", "sprengplatz-unberuehrt", "repeat-sphere"]);

export const defaultGpuLoad = { rtx: 23000, arc: 10300 };

export function gpuLoadCases(gpu, gpuLoad, queueLimit = 1) {
  return ["grenade", "haufen"].map(kind => ({
    label: `${gpu}-${kind}-gpu-load`, gpu, kind, count: kind === "haufen" ? 200 : undefined,
    gpuLoad, queueLimit, simd: 1, fps: "", present: "standard", steps: kind === "haufen" ? 1800 : 600,
  }));
}

const gpus = ["rtx", "arc"];
const cases = gpus.flatMap(gpu => scenarios.map(kind => ({
  kind, label: `${gpu}-${kind}-uncapped`, gpu, simd: 1, fps: "", present: "standard",
})));

export function casesInRound(repeat) {
  // As in the core spike, use a coprime stride and shift the starting case each round.
  return cases.map((_, position) => cases[(5 * position + repeat - 1) % cases.length]);
}

export function orderedRuns(repeats, casesForRound, label) {
  const runs = Array.from({ length: repeats }, (_, index) => {
    const repeat = index + 1;
    return casesForRound(repeat).filter(variant => !label || label === variant.label).map(variant => ({ variant, repeat }));
  }).flat();
  assert(runs.length, `No case named ${label}`);
  const hallRuns = gpus.flatMap(gpu => runs.filter(({ variant }) => variant.kind === "halle" && variant.gpu === gpu));
  return [...hallRuns, ...runs.filter(({ variant }) => variant.kind !== "halle")];
}

export function restControlRuns() {
  return cases.map(variant => ({ repeat: 1, variant: { ...variant,
    label: `${variant.label}-rest-light-control`, lightProfile: "no-rays-or-dirty-history", restControlFor: variant.label } }));
}

function metrics({ worst60, editStepToImage, shownSteps, debris, ...result }) {
  return {
    changedPixels: result.changedPixels,
    meanMs: result.meanMs,
    above16_7: result.above16_7,
    above25: result.above25,
    longestMs: result.longestMs,
    worst60MeanMs: worst60?.meanMs,
    worst60Above16_7: worst60?.above16_7,
    worst60Above25: worst60?.above25,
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
    plateDropM: result.plateDropM,
    maxTerrainPenetrationM: result.maxTerrainPenetrationM,
    terrainPenetrationOverLimitSteps: result.terrainPenetrationOverLimitSteps,
    stabilityReleasedCells: result.damage?.stabilityReleasedCells,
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
    removedOnReturnCells: debris.returnStats.removedCells,
    removedOnReturnMassKg: debris.returnStats.removedMassKg,
    returnLostCells: debris.returnStats.lostCells,
    returnGainedCells: debris.returnStats.gainedCells,
    returnLostMassKg: debris.returnStats.lostMassKg,
    returnGainedMassKg: debris.returnStats.gainedMassKg,
    maxReturnCellDeviation: debris.returnStats.maxCellDeviation,
    meanReturnCellDeviation: debris.returnStats.meanCellDeviation,
    maxReturnMassDeviationKg: debris.returnStats.maxMassDeviationKg,
    meanReturnMassDeviationKg: debris.returnStats.meanMassDeviationKg,
    terrainReturnRate: result.repeatedSpheres?.terrainReturnRate,
    fragmentCells: result.repeatedSpheres?.fragmentCells,
    particleFragmentCells: result.repeatedSpheres?.particleFragmentCells,
    particleFragmentShare: result.repeatedSpheres?.particleFragmentShare,
    restChangedPixelShare: result.rest?.pixels?.changedShare,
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
    const acceptance = metadata.kind === "repeat-sphere" ? {
      passedRepeats: group.filter(item => Object.values(item.result.repeatedSpheres.acceptance).every(Boolean)).length,
      totalRepeats: group.length,
    } : undefined;
    const hallRepeatability = metadata.kind === "halle" ? compareHallRuns(group) : undefined;
    const terrainPenetration = { limitM: group[0].result.terrainPenetrationLimitM,
      passedRepeats: group.filter(({ result }) => result.terrainPenetrationOverLimitSteps === 0).length,
      totalRepeats: group.length };
    const restStability = requiredRestCases.has(metadata.kind) ? {
      passedRepeats: group.filter(({ result }) => restEvidence(result.rest).stable).length,
      totalRepeats: group.length,
    } : undefined;
    return { ...metadata, acceptance, hallRepeatability, terrainPenetration, restStability,
      metrics: Object.fromEntries(Object.keys(all[0]).map(key => [key, range(all.map(item => item[key]))])) };
  });
}

function compareHallRuns(group) {
  const samples = group.map(({ repeat, result }) => ({ repeat, ...result.hallState }));
  const baseline = samples[0];
  const identicalSteps = samples.every(sample => sample.firstStep === baseline.firstStep && sample.finalStep === baseline.finalStep);
  const identicalHashes = Boolean(baseline.hash) && samples.every(sample => sample.hash === baseline.hash);
  const identicalFragmentCounts = Number.isInteger(baseline.impactFragments) &&
    samples.every(sample => sample.impactFragments === baseline.impactFragments);
  const settled = samples.every(sample => sample.settled);
  return { passed: samples.length >= 3 && identicalSteps && identicalHashes && identicalFragmentCounts && settled,
    identicalSteps, identicalHashes, identicalFragmentCounts, settled, samples };
}

function restEvidence(rest) {
  if (!rest?.available) return { available: false, reason: rest?.reason };
  const { seconds, pixels } = rest;
  const tested = rest.pageVisible && seconds.length >= 10 &&
    seconds.every(second => second.steps > 0 && second.poseSamples === second.steps);
  const moved = seconds.some(second => second.maxTranslationPerStepMm > 0 || second.maxRotationPerStepDegrees > 0 ||
    second.movingBodiesPeak > 0 || second.bodyMembershipChanges > 0);
  const terrainChanged = seconds.some(second => second.blocksWithChangedCells > 0);
  const blockMessages = seconds.reduce((total, second) => total + second.blockMessages, 0);
  const meshBuilds = seconds.reduce((total, second) => total + second.meshBuilds, 0);
  const particles = seconds.some(second => second.newParticles > 0);
  const staticProjection = rest.continuousRest && tested && !moved && !terrainChanged &&
    !particles && blockMessages === 0 && meshBuilds === 0;
  return { available: true, continuousRest: rest.continuousRest, reason: rest.reason, tested, moved, terrainChanged,
    blockMessages, meshBuilds, particles,
    changedPixelShare: pixels.changedShare,
    stable: staticProjection && pixels.comparisons.length === 4 && pixels.comparisons.every(sample => sample.changed === 0),
    renderingChangeWithStaticProjection: staticProjection && pixels.changedPixels > 0 };
}

export function compareRestControls(runs) {
  return runs.filter(item => item.restControlFor).map(control => {
    const normal = runs.find(item => item.label === control.restControlFor && item.repeat === 1);
    return { gpu: control.gpu, kind: control.kind, normal: restEvidence(normal?.result.rest),
      control: restEvidence(control.result.rest), lightProfile: control.lightProfile };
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
    const baseline = rows.find(item => item.gpu === gpu && item.kind === kind && !item.fps);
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
