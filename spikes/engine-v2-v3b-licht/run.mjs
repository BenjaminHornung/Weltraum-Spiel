import { execFile, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire, stripTypeScriptTypes } from "node:module";
import { cpus } from "node:os";
import { resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

const require = createRequire(import.meta.url);
const modules = process.env.V3_NODE_MODULES;
if (!modules) throw new Error("Set V3_NODE_MODULES to the V3 Playwright installation");
const { chromium } = require(resolve(modules, "playwright"));
const { PNG } = require(resolve(modules, "playwright-core/lib/utilsBundle.js"));
const chrome = process.env.V3_CHROME ?? "C:/Program Files/Google/Chrome/Application/chrome.exe";
const pwsh = "C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe";
const nvidiaSmi = "C:/Windows/System32/nvidia-smi.exe";
const git = "C:/Program Files/Git/cmd/git.exe";
const exec = promisify(execFile);
const cwd = fileURLToPath(new URL(".", import.meta.url));
const width = 1920, height = 1080;
const args = process.argv.slice(2);
const smoke = args.includes("--smoke");
const final = args.includes("--measure");
const diagnostic = args.includes("--diagnostic");
const v3Reference = args.includes("--v3-reference");
if (Number(smoke) + Number(final) + Number(diagnostic) !== 1) throw new Error("Select --smoke, --measure or --diagnostic");
if (v3Reference && !diagnostic) throw new Error("--v3-reference is only valid for diagnostics");
const onlyGpu = args.find(arg => arg === "intel" || arg === "nvidia");
const onlyMode = args.find(arg => arg.startsWith("--only="))?.slice(7);
if (onlyMode && (!smoke || !["1", "2", "3", "4"].includes(onlyMode))) throw new Error("--only=1|2|3|4 is limited to smoke runs");
const tag = args.find(arg => arg.startsWith("--tag="))?.slice(6);
if (!tag || !/^[a-z0-9-]+$/.test(tag)) throw new Error("Specify an unused --tag");
const evidence = new URL(`./evidence/${tag}/`, import.meta.url);
await mkdir(new URL("./evidence/", import.meta.url), { recursive: true });
await mkdir(evidence);
const out = name => new URL(name, evidence);

const sourceHashes = {}, buildHashes = {}, referenceSourceHashes = {}, referenceBuildHashes = {};
const files = new Map([["/idle", ["text/html", "<!doctype html><title>V3b refresh probe</title>"]]]);
const sha = data => createHash("sha256").update(data).digest("hex");
for (const name of ["index.html", "scene.ts", "shaders.ts", "main.ts", "run.mjs", "adapter-luids.ps1", "host.ps1", "webgpu-globals.d.ts"]) {
  const source = await readFile(new URL(name, import.meta.url));
  sourceHashes[name] = sha(source);
  if (name.endsWith(".ts") && !name.endsWith(".d.ts")) {
    const target = name.replace(/\.ts$/, ".js");
    const built = stripTypeScriptTypes(source.toString("utf8"), { mode: "strip", sourceUrl: name });
    buildHashes[target] = sha(built);
    files.set("/" + target, ["text/javascript", built]);
  } else if (name === "index.html") {
    buildHashes[name] = sourceHashes[name];
    files.set("/", ["text/html", source]);
  }
}
if (v3Reference) {
  for (const name of ["index.html", "scene.ts", "shaders.ts", "main.ts"]) {
    const source = await readFile(new URL(`../engine-v2-v3-darstellung/${name}`, import.meta.url));
    referenceSourceHashes[name] = sha(source);
    if (name === "index.html") {
      const half = source.toString("utf8").replace('width="1920" height="1080"', 'width="960" height="540"');
      if (half === source.toString("utf8")) throw new Error("V3 canvas dimensions changed");
      referenceBuildHashes[name] = sha(source);
      referenceBuildHashes["index-half.html"] = sha(half);
      files.set("/", ["text/html", source]);
      files.set("/half", ["text/html", half]);
    } else {
      const target = name.replace(/\.ts$/, ".js");
      const built = stripTypeScriptTypes(source.toString("utf8"), { mode: "strip", sourceUrl: name });
      referenceBuildHashes[target] = sha(built);
      files.set("/" + target, ["text/javascript", built]);
    }
  }
}
const record = { started: new Date().toISOString(), sourceHashes, buildHashes,
  ...(v3Reference ? { referenceSourceHashes, referenceBuildHashes } : {}),
  node: process.version, browserExecutable: chrome, args, resolution: [width, height], cases: [], errors: [] };
const persist = () => writeFile(out("raw.json"), JSON.stringify({ ...record, updated: new Date().toISOString() }, null, 2) + "\n");
const server = createServer((request, response) => {
  const data = files.get(new URL(request.url, "http://localhost").pathname);
  if (!data) { response.writeHead(404).end(); return; }
  response.writeHead(200, { "content-type": data[0], "cache-control": "no-store" }).end(data[1]);
});

async function host(script, options = []) {
  const { stdout } = await exec(pwsh, ["-NoProfile", "-NonInteractive", "-File", resolve(cwd, script), ...options],
    { cwd, timeout: 12000 });
  return JSON.parse(stdout);
}
const inventory = () => host("host.ps1", ["-RunnerPid", String(process.pid)]);
const sampleHost = pid => host("host.ps1", ["-GpuPid", String(pid)]);
class StopRun extends Error {}
function requireMains(sample, phase) {
  if (!sample.powerRead || sample.acLineStatus !== 1) throw new StopRun(`AC power required: ${phase}, ACLineStatus=${sample.acLineStatus}`);
}
function requireExclusive(sample) {
  const conflicts = sample.processes.filter(proc => proc.kind === "playwright-browser" || proc.kind === "benchmark-runner" ||
    /^chrome(?:\.exe)?$/i.test(proc.name));
  if (conflicts.length) throw new StopRun(`Concurrent Chrome, Playwright or benchmark processes: ${JSON.stringify(conflicts)}`);
}

function monitorMains() {
  const child = spawn(pwsh, ["-NoProfile", "-NonInteractive", "-File", resolve(cwd, "host.ps1"), "-MonitorMains"],
    { cwd, windowsHide: true });
  let supplyError, stopping = false, stderr = "";
  let ready, signalLoss;
  const started = new Promise(resolve => { ready = resolve; });
  const loss = new Promise(resolve => { signalLoss = resolve; });
  record.powerMonitor = { intervalMs: 500, started: new Date().toISOString() };
  function fail(message) {
    if (supplyError || stopping) return;
    supplyError = new StopRun(message);
    record.powerMonitor.failure = { at: new Date().toISOString(), message };
    signalLoss(supplyError);
    ready();
  }
  child.stderr.on("data", chunk => { stderr += chunk; });
  child.stdout.on("data", chunk => {
    const signal = chunk.toString().trim();
    if (signal.includes("OFF")) fail("AC power was lost or could not be confirmed");
    else if (signal.includes("AC")) ready();
  });
  child.on("error", error => fail(error.message));
  const closed = new Promise(resolve => child.once("close", code => {
    fail(`Power monitor closed (${code}): ${stderr.trim()}`);
    resolve();
  }));
  return {
    started, loss,
    assertOnline() { if (supplyError) throw supplyError; },
    async stop() {
      stopping = true;
      if (child.exitCode === null && child.pid) child.kill();
      await closed;
      record.powerMonitor.finished = new Date().toISOString();
    },
  };
}
let mains;
const onAdapter = (hostSample, luid) => hostSample.gpu.find(row => row.Name.toLowerCase().includes(luid.toLowerCase()));
const cpu = () => cpus().reduce((sum, core) => {
  sum.idle += core.times.idle;
  sum.total += Object.values(core.times).reduce((a, b) => a + b, 0);
  return sum;
}, { idle: 0, total: 0 });
const load = (from, to) => 100 * (1 - (to.idle - from.idle) / (to.total - from.total));
const stats = values => {
  if (!values.length) return null;
  const sorted = [...values].sort((a, b) => a - b);
  const percentile = p => sorted[Math.ceil(p * sorted.length) - 1];
  return { p50: percentile(0.5), p95: percentile(0.95), max: sorted.at(-1) };
};

function sampleNvidia() {
  const fields = ["timestamp", "clocks.gr", "clocks.mem", "power.draw", "pstate", "utilization.gpu",
    "utilization.memory", "temperature.gpu", "clocks_throttle_reasons.active", "display_active",
    "pcie.link.gen.current", "pcie.link.width.current"];
  const command = [`--query-gpu=${fields.join(",")}`, "--format=csv,noheader,nounits", "-lms", "250"];
  const child = spawn(nvidiaSmi, command, { cwd, windowsHide: true });
  let stdout = "", stderr = "", error;
  const started = new Date().toISOString();
  child.stdout.on("data", chunk => { stdout += chunk; });
  child.stderr.on("data", chunk => { stderr += chunk; });
  child.on("error", exception => { error = exception.message; });
  const closed = new Promise(done => child.once("close", done));
  return async () => {
    if (child.exitCode === null && child.pid) child.kill();
    const exitCode = await closed;
    return { fields, command, started, finished: new Date().toISOString(), rows: stdout.trim().split(/\r?\n/).filter(Boolean),
      error, stderr: stderr.trim(), exitCode };
  };
}

async function withDeadline(operation, description, timeout = 75000) {
  let timer;
  try {
    return await Promise.race([operation, new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error(`${description} timed out`)), timeout);
    })]);
  } finally {
    clearTimeout(timer);
  }
}

async function browserInfo(page, session, launchArgs, version) {
  const { gpu } = await session.send("SystemInfo.getInfo");
  let gpuExcerpt;
  try {
    await page.goto("chrome://gpu");
    const dawn = page.getByText(/Dawn Info/, { exact: true }).first();
    await dawn.waitFor({ timeout: 4000 });
    gpuExcerpt = await page.evaluate(() => {
      const app = document.querySelector("info-view");
      const text = app?.shadowRoot?.querySelector("#content")?.innerText ?? document.body.innerText;
      const lines = text.split(/\r?\n/).map(line => line.trim());
      const excerpt = lines.filter(line =>
        /backend\s+-|^Dawn Info|^(?:\*\s*)?WebGPU:|^GL_RENDERER\s|^Driver Vulkan API version\s|^Driver D3D12 feature level\s|^GPU\d+\s|^Optimus\s/i.test(line))
        .map(line => line.slice(0, 450)).slice(0, 25);
      const backends = [];
      for (const line of lines.slice(lines.indexOf("Dawn Info") + 1)) {
        if (/^<.+>\s+\S+\s+backend -/.test(line)) backends.push({ adapter: line, timestampQuery: false });
        else if (/^(?:\*\s*)?timestamp-query$/.test(line) && backends.length) backends.at(-1).timestampQuery = true;
      }
      return { excerpt, backends };
    });
  } catch (error) {
    gpuExcerpt = { error: error.message };
  }
  return { version, launchArgs, devices: gpu.devices, aux: gpu.auxAttributes, featureStatus: gpu.featureStatus, gpuExcerpt };
}

async function saveCrop(name, rgba, region) {
  await writeFile(out(name), PNG.sync.write({ width: region.width, height: region.height, data: Buffer.from(rgba) }));
}

function imageDifference(reference, actual, diff) {
  if (reference.length !== width * height * 4 || actual.length !== reference.length) throw new Error("Unexpected full image size");
  const histogram = new Uint32Array(256);
  let sum = 0, above10 = 0;
  for (let offset = 0; offset < reference.length; offset += 4) {
    const error = Math.max(Math.abs(reference[offset] - actual[offset]),
      Math.abs(reference[offset + 1] - actual[offset + 1]), Math.abs(reference[offset + 2] - actual[offset + 2]));
    histogram[error]++;
    sum += error;
    if (error > 10) above10++;
    if (diff) {
      const value = Math.min(255, 4 * error);
      diff[offset] = diff[offset + 1] = diff[offset + 2] = value;
      diff[offset + 3] = 255;
    }
  }
  const pixels = width * height;
  let runningCount = 0;
  const p95 = histogram.findIndex(count => (runningCount += count) >= Math.ceil(0.95 * pixels));
  return { mean: sum / pixels, p95, above10Fraction: above10 / pixels };
}

async function verifyImage(page, item) {
  const snapshot = (phase, countFaces = false) => withDeadline(page.evaluate(
    ({ phase, countFaces, motionStart }) => window.benchmark.fullFrame(phase, countFaces, motionStart),
    { phase, countFaces, motionStart: item.movingSun }), "Full image readback");
  const actual = await snapshot(0, item.mode === 1);
  if (item.movingSun) {
    const image = Buffer.from(actual.pixels, "base64");
    if (item.info.format === "bgra8unorm") {
      for (let i = 0; i < image.length; i += 4) {
        const red = image[i + 2];
        image[i + 2] = image[i];
        image[i] = red;
      }
    }
    await writeFile(out(`${item.label}-light.png`), PNG.sync.write({ width, height, data: image }));
  }
  if (item.mode === 1) {
    item.visibleFaces = actual.visibleFaces;
    if (!(item.visibleFaces > 0 && item.visibleFaces < item.info.exposedFaces)) throw new Error("Invalid count of visible faces");
    return;
  }
  const pixels = Buffer.from(actual.pixels, "base64");
  if (item.mode === 2 || item.mode === 4) {
    const alternate = await snapshot(2);
    item.phaseDifference = imageDifference(pixels, Buffer.from(alternate.pixels, "base64"));
  }
  await page.evaluate(() => window.benchmark.setMode(1));
  const reference = await snapshot(0);
  await page.evaluate(mode => window.benchmark.setMode(mode), item.mode);
  const diff = Buffer.alloc(pixels.length);
  item.imageComparison = imageDifference(Buffer.from(reference.pixels, "base64"), pixels, diff);
  item.differenceImage = `${item.label}-diff.png`;
  await writeFile(out(item.differenceImage), PNG.sync.write({ width, height, data: diff }));
}

function validGpuTime(ms) {
  if (!Number.isFinite(ms) || ms <= 0) throw new Error("Invalid event GPU timestamp");
  return ms;
}

async function verifyEdits(page, item) {
  const refs = {};
  const off = {};
  const transition = async (mode, present) => page.evaluate(async ({ mode, present, moving }) => {
    window.benchmark.setMode(mode);
    window.benchmark.setBlock(present);
    return moving && mode === 1 ? window.benchmark.motionReference() : [await window.benchmark.reference()];
  }, { mode, present, moving: item.movingSun });
  for (const present of [false, true]) {
    refs[present] = await transition(1, present);
    off[present] = await transition(0, present);
    await saveCrop(`${item.label}-reference-${present}.png`, refs[present][0], item.info.region);
  }
  const deltas = refs.true.map((pixels, frame) => pixels.map((value, index) => Math.abs(value - refs.false[frame][index]))
    .filter((_, index) => index % 4 !== 3));
  const offMax = Math.max(...off.true[0].map((value, index) => Math.abs(value - off.false[0][index])));
  const changedFraction = Math.min(...deltas.map(samples => samples.filter(delta => delta >= 20).length / samples.length));
  item.reference = { refs, off, offMax, changedFraction, delta: stats(deltas[0]), angles: deltas.map((_, i) => i * item.info.sunStepDegrees) };
  if (offMax !== 0 || changedFraction < 0.95) throw new Error("Probe must see a strong lighting change on unchanged geometry");

  const last = await page.evaluate(mode => window.benchmark.setMode(mode), item.mode);
  await page.waitForFunction(target => window.benchmark.status().completed >= target, last + (item.mode === 2 || item.mode === 4 ? 36 : 2));
  // The edited states are probed in both directions. Every probe retains all 32 frame comparisons.
  item.edits = [];
  for (let index = 0; index < 8; index++) {
    const expectedState = index % 2 === 1;
    const { firstImage, finalImage, ...edit } = await withDeadline(page.evaluate(reference =>
      window.benchmark.inspectEdit(reference), refs[expectedState]), "Edit readback", 45000);
    if (edit.blockPresent !== expectedState) throw new Error("Block state did not toggle");
    validGpuTime(edit.gpuMs);
    item.edits.push(edit);
    if (index < 2) {
      await saveCrop(`${item.label}-edit-${index + 1}-first.png`, firstImage, item.info.region);
      await saveCrop(`${item.label}-edit-${index + 1}-${edit.match ? "match" : "last"}.png`, finalImage, item.info.region);
    }
  }
  const matches = item.edits.map(edit => edit.match).filter(Boolean);
  item.editStats = { matched: matches.length, expected: 8, frames: stats(matches.map(match => match.frames)),
    submittedFrames: stats(matches.map(match => match.submittedFrames)), millis: stats(matches.map(match => match.millis)),
    gpuMs: stats(item.edits.map(edit => edit.gpuMs)), invalidated: stats(item.edits.map(edit => edit.lastInvalidation)) };
  if (matches.length !== 8) throw new Error(`Only ${matches.length}/8 edits converged to full-resolution reference`);
  if (item.mode === 3 && !item.movingSun) {
    const { reference, check } = await page.evaluate(async () => {
      const benchmark = window.benchmark;
      benchmark.setMode(1);
      benchmark.setSun([0.9, 0.27, 0.34]);
      const reference = await benchmark.reference();
      benchmark.setMode(3);
      return { reference, check: await benchmark.timedReference() };
    });
    const errors = check.rgba.map((value, index) => Math.abs(value - reference[index])).filter((_, index) => index % 4 !== 3);
    const meanAbsolute = errors.reduce((a, b) => a + b, 0) / errors.length;
    const p95Absolute = stats(errors).p95;
    const changed = reference.filter((value, index) => index % 4 !== 3 && Math.abs(value - refs.true[0][index]) >= 20).length;
    item.sunCheck = { meanAbsolute, p95Absolute, changedFraction: changed / errors.length,
      gpuMs: validGpuTime(check.gpuMs), invalidated: check.lastInvalidation };
    if (check.lastInvalidation !== item.info.exposedFaces) throw new Error("Sun change did not invalidate all exposed faces");
    if (meanAbsolute > item.info.tolerances.meanAbsolute || p95Absolute > item.info.tolerances.p95Absolute ||
        item.sunCheck.changedFraction < 0.95) throw new Error("Sun change did not refresh the face cache to the full-resolution reference");
  }
}

async function measureV3(page, seconds) {
  return page.evaluate(async seconds => {
    const times = [], gpuMs = [];
    let batches = 0;
    let cut = -1;
    while (cut === -1) {
      const batch = await window.benchmark.measure(240);
      if (batch.hidden) throw new Error("V3 measurement tab was hidden");
      batches++;
      times.push(...batch.times);
      gpuMs.push(...batch.gpuMs);
      cut = times.findIndex(time => time - times[0] >= seconds * 1000);
    }
    return { times: times.slice(0, cut + 1), gpuMs: gpuMs.slice(0, cut + 1), hidden: document.hidden, batches };
  }, seconds);
}

async function runCase(vendor, configuration, url) {
  const { mode, label: kind, scale = 1, cadence, uncapped, movingSun = false } = configuration;
  const item = { label: `${vendor}-${kind}`, vendor, mode, scale, cadence, uncapped, movingSun, status: "started", errors: [], warnings: [] };
  record.cases.push(item);
  let browser;
  try {
    mains.assertOnline();
    item.preflight = await inventory();
    requireMains(item.preflight, item.label);
    requireExclusive(item.preflight);
    const launchArgs = ["--enable-webgpu-developer-features", "--window-position=-2410,-860", "--window-size=2000,1200"];
    if (vendor === "nvidia") launchArgs.push("--force-high-performance-gpu");
    if (uncapped) launchArgs.push("--disable-frame-rate-limit");
    browser = await chromium.launch({ executablePath: chrome, headless: false, args: launchArgs,
      ignoreDefaultArgs: ["--enable-unsafe-swiftshader"], chromiumSandbox: true });
    const session = await browser.newBrowserCDPSession();
    const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 1 });
    const page = await context.newPage();
    item.browser = await browserInfo(page, session, launchArgs, browser.version());
    await page.goto(url + "/idle");
    const idle = await page.evaluate(async () => {
      const times = [];
      for (let index = 0; index < 60; index++) times.push(await new Promise(requestAnimationFrame));
      return { times, screenX, screenY, outerWidth, outerHeight, screenWidth: screen.width, screenHeight: screen.height };
    });
    item.idleCadence = { ...idle, intervalMs: stats(idle.times.slice(1).map((time, index) => time - idle.times[index])) };
    const { processInfo } = await session.send("SystemInfo.getProcessInfo");
    const gpuPid = processInfo.find(proc => proc.type.toLowerCase() === "gpu")?.id;
    if (!gpuPid) throw new Error("Missing Chrome GPU PID");
    item.gpuPid = gpuPid;
    item.baseline = await sampleHost(gpuPid);
    page.on("pageerror", error => item.errors.push(error.message));
    page.on("console", message => {
      if (message.type() === "error" && !message.text().includes("404")) item.errors.push(message.text());
      if (message.type() === "warning" && !item.warnings.includes(message.text())) item.warnings.push(message.text());
    });
    const route = v3Reference ? `${scale === 0.5 ? "/half" : "/"}?variant=A&light=1` :
      `/?mode=${mode}&scale=${scale}&cadence=${cadence ?? 0}&sun=${movingSun ? "moving" : "fixed"}`;
    await page.goto(url + route);
    await page.waitForFunction(() => window.benchmark || window.benchmarkError, {}, { timeout: 45000 });
    item.info = await page.evaluate(() => {
      if (window.benchmarkError) throw new Error(window.benchmarkError);
      return window.benchmark.info;
    });
    const expected = vendor === "nvidia" ? "0x2db9" : "0x7d51";
    if (item.info.adapterInfo.vendor !== vendor || item.info.adapterInfo.device !== expected || item.info.adapterInfo.isFallbackAdapter) {
      throw new Error(`Unexpected WebGPU adapter: ${JSON.stringify(item.info.adapterInfo)}`);
    }
    item.dawnCandidates = item.browser.gpuExcerpt?.backends?.filter(entry => entry.adapter.includes(item.info.adapterInfo.description));
    const timestampBackends = item.dawnCandidates?.filter(entry => entry.timestampQuery);
    if (timestampBackends?.length === 1) item.dawnBackend = timestampBackends[0].adapter;
    const adapter = record.dxgi.find(item => item.Device === expected);
    if (!adapter) throw new Error("WebGPU device does not match a DXGI adapter");
    await page.waitForFunction(() => window.benchmark.status().completed >= 20 || window.benchmark.status().fatal,
      {}, { timeout: 45000 });
    item.before = await sampleHost(gpuPid);
    requireMains(item.before, `${item.label} before sample`);
    const stopNvidia = vendor === "nvidia" ? sampleNvidia() : undefined;
    try {
      const before = cpu();
      await delay(500);
      const start = cpu();
      item.sampleStart = new Date().toISOString();
      mains.assertOnline();
      const duration = smoke ? 2 : 20;
      const sampling = v3Reference ? measureV3(page, duration) :
        page.evaluate(seconds => window.benchmark.measure(seconds), duration);
      item.performance = await withDeadline(Promise.race([sampling, mains.loss.then(error => { throw error; })]), "Frame sample");
      item.sampleEnd = new Date().toISOString();
      const end = cpu();
      await delay(500);
      item.cpu = { before: load(before, start), during: load(start, end), after: load(end, cpu()) };
    } finally {
      if (stopNvidia) item.nvidia = await stopNvidia();
    }
    item.after = await sampleHost(gpuPid);
    requireMains(item.after, `${item.label} after sample`);
    item.wddm = { luid: adapter.Luid, baseline: onAdapter(item.baseline, adapter.Luid),
      before: onAdapter(item.before, adapter.Luid), after: onAdapter(item.after, adapter.Luid) };
    item.allocatedBytes = Object.values(item.info.allocations).reduce((a, b) => a + b, 0) + (item.info.transientBytes?.timestampReadbackMax ?? 0);
    if (!item.wddm.before || !item.wddm.after) item.errors.push("Missing WDDM sample for the tested adapter");
    const { times, gpuMs, hidden } = item.performance;
    const screen = await page.evaluate(() => ({ width: innerWidth, height: innerHeight, dpr: devicePixelRatio, hidden: document.hidden }));
    item.screen = screen;
    if (hidden || screen.hidden || Math.abs(screen.dpr - 1) > 1e-6 || screen.width !== width || screen.height !== height ||
        item.info.width !== width * scale || item.info.height !== height * scale) throw new Error("Unexpected viewport, canvas, DPR or visibility");
    if (times.length !== gpuMs.length || times.length < 2 || gpuMs.some(ms => !Number.isFinite(ms) || ms <= 0)) {
      throw new Error("Invalid GPU timestamps");
    }
    const duration = times.at(-1) - times[0];
    item.frameStats = { samples: times.length, duration, fps: (times.length - 1) * 1000 / duration, gpuMs: stats(gpuMs),
      intervalMs: stats(times.slice(1).map((value, index) => value - times[index])) };
    if (!diagnostic) {
      if (!movingSun) await page.screenshot({ path: fileURLToPath(out(`${item.label}-light.png`)), scale: "css", timeout: 20000 });
      await verifyImage(page, item);
      await page.evaluate(() => {
        window.benchmark.setMode(0);
        return window.benchmark.reference();
      });
      await page.screenshot({ path: fileURLToPath(out(`${item.label}-off.png`)), scale: "css", timeout: 20000 });
      await verifyEdits(page, item);
    }
    const status = await page.evaluate(() => window.benchmark.status());
    if (status.fatal) throw new Error(status.fatal);
    item.status = item.errors.length ? "failed" : "ok";
  } catch (error) {
    item.errors.push(error.message);
    item.status = "failed";
    if (error instanceof StopRun || error.message.includes("spawn EPERM")) throw error;
  } finally {
    await browser?.close();
    await persist();
    console.log(JSON.stringify({ label: item.label, status: item.status, frameStats: item.frameStats, editStats: item.editStats,
      image: item.imageComparison, visibleFaces: item.visibleFaces, sun: item.sunCheck, errors: item.errors }));
  }
}

try {
  const { stdout: revision } = await exec(git, ["rev-parse", "HEAD"], { cwd });
  record.revision = revision.trim();
  record.before = await inventory();
  requireMains(record.before, "suite preflight");
  requireExclusive(record.before);
  mains = monitorMains();
  await withDeadline(mains.started, "AC power monitor", 12000);
  mains.assertOnline();
  record.dxgi = await host("adapter-luids.ps1");
  await new Promise((done, fail) => { server.once("error", fail); server.listen(0, "127.0.0.1", done); });
  const url = `http://127.0.0.1:${server.address().port}`;
  const methods = [{ mode: 1, label: "1" }, { mode: 2, label: "2a" }, { mode: 4, label: "2b" }, { mode: 3, label: "3" }];
  const configurations = diagnostic ? [
    { mode: 1, label: "full-default" },
    { mode: 1, label: "half-default", scale: 0.5 },
    { mode: 1, label: "full-no-limit", uncapped: true },
    { mode: 1, label: "half-no-limit", scale: 0.5, uncapped: true },
    ...(v3Reference ? [] : [{ mode: 1, label: "full-30hz", cadence: 30 }]),
  ] : onlyMode ? methods.filter(method => method.mode === Number(onlyMode)) :
    [...methods, ...methods.map(method => ({ ...method, label: `${method.label}-moving`, movingSun: true }))];
  for (const vendor of onlyGpu ? [onlyGpu] : ["nvidia", "intel"]) {
    for (const configuration of configurations) await runCase(vendor, configuration, url);
  }
} catch (error) {
  record.errors.push(error.message);
  console.error(error.message);
} finally {
  server.close();
  await mains?.stop();
  try {
    record.after = await inventory();
  } catch (error) {
    record.errors.push(error.message);
  }
  record.finished = new Date().toISOString();
  await persist();
}
process.exitCode = record.errors.length || record.cases.some(item => item.status !== "ok") ? 1 : 0;
