import assert from "node:assert/strict";

const cases = ["rtx", "arc"].flatMap(gpu => ["sphere", "grenade", "haufen"].flatMap(kind => {
  const standard = ["compound", "voxels"].flatMap(shape => ["", "20"].map(fps => ({
    label: `${gpu}-${kind}-${shape}-${fps || "uncapped"}`, gpu, kind, shape, simd: 1, fps, present: "standard",
  })));
  return [...standard, {
    label: `${gpu}-${kind}-voxels-20-every-vsync`, gpu, kind, shape: "voxels", simd: 1, fps: "20", present: "every-vsync",
  }];
}));

export function casesInRound(repeat) {
  // As in the core spike, use a coprime stride and shift the starting case each round.
  return cases.map((_, position) => cases[(7 * position + repeat - 1) % cases.length]);
}

function metrics({ worst60, editStepToImage, shownSteps, ...result }) {
  return {
    changedPixels: result.changedPixels,
    meanMs: result.meanMs,
    above16_7: result.above16_7,
    longestMs: result.longestMs,
    worst60MeanMs: worst60.meanMs,
    worst60Above16_7: worst60.above16_7,
    worst60LongestMs: worst60.longestMs,
    movingBodiesPeak: result.movingBodiesPeak,
    observedStepsPerSecond: result.observedStepsPerSecond,
    idleRafHz: result.idleRafHz,
    cpuFrameIntervalP50Ms: result.cpuFrameIntervalP50Ms,
    gpuFrameP95Ms: result.gpuFrameP95Ms,
    gpuRasterP95Ms: result.gpuRasterP95Ms,
    gpuLightP95Ms: result.gpuLightP95Ms,
    gpuComposeP95Ms: result.gpuComposeP95Ms,
    editToSubmitMs: editStepToImage?.toSubmitMs,
    editToDoneMs: editStepToImage?.toDoneMs,
    framesToSubmit: editStepToImage?.framesToSubmit,
    targetSlotsToSubmit: editStepToImage?.targetSlotsToSubmit,
    displayFps: result.displayFps,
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
    return { ...metadata,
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
  return rows.filter(row => row.fps === "" && row.present === "standard").map(row => {
    const { gpu, kind, shape } = row;
    const other = rows.find(item => item.gpu === gpu && item.kind === kind && item.shape === shape &&
      item.fps === "20" && item.present === "standard");
    assert(other, `Missing comparison for ${gpu}, ${kind}, ${shape}`);
    return { gpu, kind, shape, ...describeChanges(row.metrics, other.metrics) };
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
