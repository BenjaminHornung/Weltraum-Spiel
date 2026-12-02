import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";

const require = createRequire(import.meta.url);
const { PNG } = require(path.join(path.dirname(require.resolve("playwright-core/package.json")), "lib/utilsBundle.js"));
const baseline = fileURLToPath(new URL("../../../../docs/hestia/engine-v2/integration-2/rohdaten/", import.meta.url));
const out = process.argv[2];
assert(out && path.isAbsolute(out), "Pass the absolute G6 evidence directory");
const json = async (dir, file) => JSON.parse(await readFile(path.join(dir, file), "utf8"));
const caseName = name => name.normalize("NFC").toLowerCase();
const findDirectory = async (dir, name) => {
  const entries = await readdir(dir, { withFileTypes: true });
  const entry = entries.find(item => item.isDirectory() && caseName(item.name) === caseName(name));
  assert(entry, `Missing ${name} in ${dir}`);
  return path.join(dir, entry.name);
};

async function pixels(left, right) {
  const [a, b] = await Promise.all([left, right].map(async file => PNG.sync.read(await readFile(file))));
  assert.deepEqual([a.width, a.height], [b.width, b.height]);
  let changed = 0, maxChannel = 0;
  for (let i = 0; i < a.data.length; i += 4) {
    let delta = 0;
    for (let c = 0; c < 4; c++) delta = Math.max(delta, Math.abs(a.data[i + c] - b.data[i + c]));
    if (delta) changed++;
    maxChannel = Math.max(maxChannel, delta);
  }
  return { changed, maxChannel, width: a.width, height: a.height };
}

const result = { baseline: "a78e2053/integration-2", lagune: [], wueste: [], sprengplatz: [], licht: [], kugelkontrolle: [], fehlendeRohdaten: [] };
async function newArtifact(file, read) {
  try {
    return await read();
  } catch (error) {
    if (error.code !== "ENOENT" || path.resolve(error.path) !== path.resolve(file)) throw error;
    result.fehlendeRohdaten.push(path.relative(out, file));
    return null;
  }
}
const lagoonBase = path.join(baseline, "lagune"), lagoonNow = path.join(out, "lagune");
const [oldLagoon, newLagoon] = await Promise.all([json(lagoonBase, "messung.json"), json(lagoonNow, "messung.json")]);
for (const field of ["poses", "seed", "waterTime", "warmup", "settle", "samplesPerView"]) {
  assert.deepEqual(oldLagoon[field], newLagoon[field], field);
}
assert.equal(newLagoon.status, "PASS");
assert.equal(newLagoon.cases.length, 4);
result.laguneVersuche = [oldLagoon, newLagoon].map(({ browser, harness, hash }) => ({ browser, harness, hash }));
for (const previous of oldLagoon.cases) {
  const current = newLagoon.cases.find(item =>
    item.width === previous.width && item.height === previous.height && item.quality === previous.quality);
  assert.deepEqual(current?.adapter, previous.adapter);
  for (const [view, left] of Object.entries(previous.views)) {
    const right = current.views[view];
    const row = { view, width: current.width, height: current.height, quality: current.quality,
      p95Before: left.p95.frameMs, p95After: right.p95.frameMs, samples: right.samples.length };
    if (left.image) {
      row.image = await pixels(path.join(lagoonBase, left.image), path.join(lagoonNow, right.image));
      row.mask = await pixels(path.join(lagoonBase, left.image.replace(".png", "-maske.png")),
        path.join(lagoonNow, right.image.replace(".png", "-maske.png")));
    }
    result.lagune.push(row);
  }
}

const browser = path.join(out, "browser");
const productName = "lagune-produkt-ruhe-Lagune-1e4b2--und-gehaltenem-Kernschritt";
const productLagoon = async dir => {
  const { browser, adapter, product, before, after, late } = await json(dir, "produkt-raf.json");
  return { browser, adapter, product,
    changed: [before, after, late].map(item => item.full.changedPixels), hole: late.fromIntact.hole };
};
result.laguneProdukt = {
  previous: await productLagoon(path.join(baseline, "lagune-produkt", productName)),
  current: await productLagoon(await findDirectory(browser, productName)),
};

for (const name of await readdir(path.join(baseline, "wueste"))) {
  const before = path.join(baseline, "wueste", name);
  const after = await findDirectory(browser, name);
  const files = await readdir(before);
  const row = { name, images: {} };
  for (const file of files.filter(file => file.endsWith(".png"))) {
    const current = path.join(after, file);
    row.images[file] = await newArtifact(current, () => pixels(path.join(before, file), current));
  }
  if (files.includes("sichtbarkeit.json")) {
    const [a, b] = await Promise.all([json(before, "sichtbarkeit.json"), json(after, "sichtbarkeit.json")]);
    row.visibility = [a, b].map(({ complete, visibleInstances, plantPixels, unmatchedPlantPixels }) =>
      ({ complete, visibleInstances, plantPixels, unmatchedPlantPixels }));
  }
  if (files.includes("zeiten.json")) {
    const [a, b] = await Promise.all([json(before, "zeiten.json"), json(after, "zeiten.json")]);
    row.timing = [a, b].map(({ browser, adapter, fixed, travel }) => ({ browser, adapter, fixed, travel }));
  }
  if (files.includes("sand-eingriff.json")) {
    const file = "sand-eingriff.json";
    const [a, b] = await Promise.all([json(before, file), newArtifact(path.join(after, file), () => json(after, file))]);
    row.edit = [a, b].map(item => item && ({
      cell: item.input.cell, changedPixels: item.changedPixels, step: item.core.report.step,
      removed: item.application?.removed ?? item.core.report.removedCells, applied: item.application,
    }));
  }
  result.wueste.push(row);
}

for (const name of await readdir(path.join(baseline, "sprengplatz"))) {
  const before = path.join(baseline, "sprengplatz", name);
  const after = await findDirectory(browser, name);
  if (name.startsWith("light-stability")) {
    const [a, b] = await Promise.all([json(before, "light-stability.json"), json(after, "light-stability.json")]);
    result.licht.push({ name, previous: a.pixels.comparisons.map(item => item.changed),
      current: b.pixels.comparisons.map(item => item.changed), gpuP95: [a.gpuP95, b.gpuP95], adapter: b.adapter });
  } else {
    const files = (await readdir(before)).filter(file => file.endsWith(".png"));
    const images = {};
    for (const file of files) images[file] = await pixels(path.join(before, file), path.join(after, file));
    const file = "replay-result.json";
    const replay = await Promise.all([json(before, file), newArtifact(path.join(after, file), () => json(after, file))]);
    const details = await Promise.all([json(before, "browser.json"), json(after, "browser.json")]);
    result.sprengplatz.push({ name, browser: details.map(item => item.browser), replay, images,
      changeStep: details.map(item => item.runs[0]?.firstStep) });
  }
}

const oldSphere = path.join(baseline, "sprengplatz-kugel-kontrolle");
const sphere = await json(oldSphere, "abgleich.json");
let serialSphere;
for (const threads of [0, 6]) {
  const dirs = (await readdir(browser)).filter(dir => dir.startsWith("hard-limits-scenery-") && dir.endsWith(`-${threads}T`));
  assert.equal(dirs.length, 1, `Expected one fixed-step sphere capture with ${threads} threads`);
  const dir = path.join(browser, dirs[0]);
  const current = await json(dir, "kugelkontrolle.json");
  serialSphere ??= { dir, current };
  const replay = await json(dir, "replay-result.json");
  const previous = sphere.lanes.find(lane => lane.core.threads === threads && lane.name.startsWith("integration"));
  const fixedFrames = [];
  for (const a of previous.frames) {
    const b = current.frames.find(frame => frame.step === a.step);
    const serialFrame = serialSphere.current.frames.find(frame => frame.step === a.step);
    fixedFrames.push({ step: a.step, oldFrame: a.frame, newFrame: b.frame,
      pixelsAgainstIntegration: await pixels(path.join(oldSphere, a.file), path.join(dir, b.file)),
      pixelsAgainstNewSerial: threads === 0 ? undefined : await pixels(path.join(serialSphere.dir, serialFrame.file), path.join(dir, b.file)) });
  }
  result.kugelkontrolle.push({ threads, oldHash: previous.end.hash, newHash: current.end.hash,
    oldRemoved: previous.edit.removed, newRemoved: current.end.removed, applied: [current.end.firstRemovedAt, current.end.lastRemovedAt],
    replay, fixedFrames });
}
const materialCases = (await readdir(browser)).filter(dir => dir.startsWith("hard-limits-scenery-") && dir.endsWith("-im-Canvas"));
assert.equal(materialCases.length, 1, "Expected one city particle material capture");
result.partikelmaterial = await json(path.join(browser, materialCases[0]), "partikelmaterial.json");
result.partikelmaterial.bild = `browser/${materialCases[0]}/partikel-canvas.png`;
if (process.argv[3] === "--followup") {
  const previous = fileURLToPath(new URL("../../../../docs/hestia/engine-v2/phase-4/harte-grenzen/rohdaten/referenzen/g6-abnahme/", import.meta.url));
  const images = [];
  for (const stage of ["lagune", "browser"]) {
    const dir = path.join(previous, stage);
    const files = await readdir(dir, { recursive: true });
    for (const file of files.filter(file => file.endsWith(".png")).sort()) {
      const current = path.join(out, stage, file);
      images.push({ file: path.posix.join(stage, file.replaceAll("\\", "/")),
        pixels: await newArtifact(current, () => pixels(path.join(dir, file), current)) });
    }
  }
  result.abnahmevergleich = { revision: "8b33c042", images };
}
console.log(JSON.stringify(result, null, 2));
assert.deepEqual(result.fehlendeRohdaten, [], "G6 requires all comparison artifacts");
assert.equal(result.kugelkontrolle[0].newHash, result.kugelkontrolle[1].newHash);
assert.ok(result.kugelkontrolle[1].fixedFrames.every(frame => frame.pixelsAgainstNewSerial.changed === 0),
  "The fixed-step sphere should match across candidate SIMD executions");
