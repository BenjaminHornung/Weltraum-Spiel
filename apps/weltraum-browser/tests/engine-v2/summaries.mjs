import assert from "node:assert/strict";

const cases = ["compound", "voxels"].flatMap(shape => [0, 1].flatMap(simd => ["", "20"].map(fps => ({
  label: `simd-${simd}-${shape}-${fps || "uncapped"}`, shape, simd, fps,
}))));
const kinds = ["cut", "grenade"];

export function casesInRound(repeat) {
  // As in the core spike, use a coprime stride and shift the starting case each round.
  return cases.map((_, position) => cases[(5 * position + repeat - 1) % cases.length]);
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
    editToSubmitMs: editStepToImage.toSubmitMs,
    editToDoneMs: editStepToImage.toDoneMs,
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
  return cases.flatMap(metadata => kinds.map(kind => {
    const group = runs.filter(item => item.label === metadata.label);
    assert.equal(new Set(group.map(item => item.repeat)).size, repeats, `Missing repeats: ${metadata.label}`);
    assert.equal(group.length, repeats, `Duplicate repeats: ${metadata.label}`);
    const all = group.map(item => metrics(item.results.find(result => result.kind === kind)));
    return { ...metadata, kind,
      metrics: Object.fromEntries(Object.keys(all[0]).map(key => [key, range(all.map(item => item[key]))])) };
  }));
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

function compare(rows, key) {
  const baseline = key === "fps" ? "" : 0;
  const candidate = key === "fps" ? "20" : 1;
  return rows.filter(row => row[key] === baseline).map(row => {
    const { shape, simd, fps, kind } = row;
    const other = rows.find(item => item.kind === kind && item.shape === shape && item[key] === candidate &&
      (key === "fps" ? item.simd === simd : item.fps === fps));
    assert(other, `Missing comparison for ${kind}, ${shape}, ${simd}, ${fps}`);
    return { shape, kind, ...(key === "fps" ? { simd } : { fps }), ...describeChanges(row.metrics, other.metrics) };
  });
}

export function throttlePairs(round) {
  const rows = round.flatMap(({ shape, simd, fps, results }) =>
    results.map(result => ({ shape, simd, fps, kind: result.kind, metrics: metrics(result) })));
  return compare(rows, "fps");
}

export function compareMedians(summaries) {
  const rows = summaries.map(row => ({ ...row,
    metrics: Object.fromEntries(Object.entries(row.metrics).map(([key, stats]) => [key, stats.median])) }));
  return { throttle: compare(rows, "fps"), simd: compare(rows, "simd") };
}
