import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { stripTypeScriptTypes } from "node:module";
import { cpus } from "node:os";
import { resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

const require = createRequire(import.meta.url);
const modules = process.env.V3_NODE_MODULES;
if (!modules) throw new Error("Set V3_NODE_MODULES to an existing installation containing Playwright");
const { chromium } = require(resolve(modules, "playwright"));
const { jpegjs } = require(resolve(modules, "playwright-core/lib/utilsBundle.js"));
const chrome = process.env.V3_CHROME ?? "C:/Program Files/Google/Chrome/Application/chrome.exe";
const pwsh = process.env.V3_POWERSHELL ?? "C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe";
const exec = promisify(execFile);
const width = 1920;
const height = 1080;
const args = process.argv.slice(2);
const smoke = args.includes("--smoke");
const uncapped = args.includes("--uncapped");
const onlyGpu = args.find(arg => arg === "intel" || arg === "nvidia");
const tag = args.find(arg => arg.startsWith("--tag="))?.slice(6) ?? (smoke ? "smoke" : "final");
if (!/^[a-z0-9-]+$/.test(tag)) throw new Error("Invalid evidence tag");
const evidence = new URL(`./evidence/${tag}/`, import.meta.url);
await mkdir(evidence, { recursive: true });

const files = new Map();
files.set("/idle", ["text/html", "<!doctype html><title>V3 refresh probe</title>"]);
const sourceHashes = {};
const buildHashes = {};
const sha = data => createHash("sha256").update(data).digest("hex");
for (const name of ["index.html", "scene.ts", "shaders.ts", "main.ts", "run.mjs", "adapter-luids.ps1"]) {
  const source = await readFile(new URL(name, import.meta.url), "utf8");
  sourceHashes[name] = sha(source);
  if (name.endsWith(".ts")) {
    const target = name.replace(/\.ts$/, ".js");
    const built = stripTypeScriptTypes(source, { mode: "strip", sourceUrl: name });
    buildHashes[target] = sha(built);
    files.set("/" + target, ["text/javascript", built]);
  } else if (name === "index.html") {
    buildHashes[name] = sourceHashes[name];
    files.set("/", ["text/html", source]);
  }
}
const git = process.env.V3_GIT ?? "C:/Program Files/Git/cmd/git.exe";
const { stdout: revision } = await exec(git, ["rev-parse", "HEAD"]);
const { stdout: dxgiOutput } = await exec(pwsh, [
  "-NoProfile", "-NonInteractive", "-File", fileURLToPath(new URL("adapter-luids.ps1", import.meta.url)),
]);
const dxgi = JSON.parse(dxgiOutput);
const started = new Date().toISOString();
const server = createServer((request, response) => {
  const data = files.get(new URL(request.url, "http://localhost").pathname);
  if (!data) { response.writeHead(404).end(); return; }
  response.writeHead(200, { "content-type": data[0], "cache-control": "no-store" }).end(data[1]);
});
await new Promise((done, fail) => { server.once("error", fail); server.listen(0, "127.0.0.1", done); });

const cases = [];
const hardware = [];
const out = name => new URL(name, evidence);
async function persist() {
  await writeFile(out(onlyGpu ? `raw-${onlyGpu}.json` : "raw.json"), JSON.stringify({
    started, finished: new Date().toISOString(), revision: revision.trim(), sourceHashes, buildHashes,
    resolution: [width, height], node: process.version, browserExecutable: chrome, smoke, uncapped, dxgi, hardware, cases,
  }, null, 2) + "\n");
}

const nowCpu = () => cpus().reduce((value, cpu) => {
  value.idle += cpu.times.idle;
  value.total += Object.values(cpu.times).reduce((a, b) => a + b, 0);
  return value;
}, { idle: 0, total: 0 });
const cpuLoad = (a, b) => (1 - (b.idle - a.idle) / (b.total - a.total)) * 100;
async function hostSample(gpuPid) {
  const command = `
$ErrorActionPreference='Stop'
$gpu = @(Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUProcessMemory -Filter "Name LIKE 'pid_${gpuPid}_%'" | Select-Object Name,DedicatedUsage,SharedUsage,LocalUsage,NonLocalUsage,TotalCommitted)
$top = @(Get-CimInstance Win32_PerfFormattedData_PerfProc_Process | Where-Object Name -NotIn '_Total','Idle' | Sort-Object PercentProcessorTime -Descending | Select-Object -First 8 Name,IDProcess,PercentProcessorTime)
$video = @(Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion,CurrentRefreshRate,CurrentHorizontalResolution,CurrentVerticalResolution)
[pscustomobject]@{gpu=$gpu;top=$top;video=$video} | ConvertTo-Json -Depth 5 -Compress`;
  try {
    const { stdout } = await exec(pwsh, ["-NoProfile", "-NonInteractive", "-Command", command], { timeout: 12000 });
    return JSON.parse(stdout);
  } catch (error) {
    return { error: error.stderr?.trim() || error.message };
  }
}

function pixelMarker(data) {
  const raw = jpegjs.decode(Buffer.from(data, "base64"), { useTArray: true });
  let value = 0;
  for (let bit = 0; bit < 32; bit++) {
    if (raw.data[(4 * raw.width + bit * 4 + 2) * 4] > 127) value |= 1 << bit;
  }
  if ((value >>> 24) !== 0xa5) return null;
  return { raw, frame: value & 65535, revision: (value >>> 16) & 255 };
}

function cropStats(image, [x, y]) {
  const color = [0, 0, 0];
  let pixels = 0;
  for (let dy = -4; dy <= 4; dy++) {
    for (let dx = -4; dx <= 4; dx++) {
      const at = ((y + dy) * image.width + x + dx) * 4;
      for (let channel = 0; channel < 3; channel++) color[channel] += image.data[at + channel];
      pixels++;
    }
  }
  return color.map(total => total / pixels);
}
const colorDelta = (a, b) => Math.max(...a.map((component, index) => Math.abs(component - b[index])));

async function observeGpuEdits(page, record) {
  record.gpuEdits = [];
  let previous = (await page.evaluate(() => window.benchmark.inspectEdit(false))).pixel;
  for (let i = 0; i < (smoke ? 2 : 8); i++) {
    const { edit, pixel } = await page.evaluate(() => window.benchmark.inspectEdit(true));
    const result = {
      ...edit, pixel, previousColor: previous.rgb, colorDelta: colorDelta(pixel.rgb, previous.rgb),
      frames: pixel.frame - edit.firstFrame + 1, ticks: pixel.tick - edit.firstTick + 1,
      millis: pixel.time - edit.time,
    };
    record.gpuEdits.push(result);
    if (result.colorDelta < 12 || result.millis < 0) throw new Error(`Changed canvas pixel not verified: ${JSON.stringify(result)}`);
    previous = pixel;
    await delay(45);
  }
}

async function observeEdits(page, editPixel, label, record) {
  const session = await page.context().newCDPSession(page);
  const observations = new Map();
  const captures = {};
  const baseline = await page.evaluate(() => window.benchmark.getRevision());
  record.edits = [];
  record.captureErrors = [];
  session.on("Page.screencastFrame", ({ data, sessionId, metadata }) => {
    void session.send("Page.screencastFrameAck", { sessionId }).catch(() => {});
    try {
      // Once each revision is observed, drop further images of the same revision.
      // Decoding the probe runs in Node, outside Chrome.
      const decoded = pixelMarker(data);
      if (!decoded || observations.has(decoded.revision)) return;
      if (decoded.raw.width !== width || decoded.raw.height !== height) {
        throw new Error(`Screencast returned ${decoded.raw.width}x${decoded.raw.height}`);
      }
      const color = cropStats(decoded.raw, editPixel);
      observations.set(decoded.revision, { frame: decoded.frame, time: metadata.timestamp * 1000, color });
      if (decoded.revision <= baseline + 1) captures[decoded.revision - baseline] = Buffer.from(data, "base64");
    } catch (error) {
      if (!record.captureErrors.includes(error.message)) record.captureErrors.push(error.message);
    }
  });
  async function waitForRevision(revision) {
    const deadline = Date.now() + 8000;
    while (!observations.has(revision) && Date.now() < deadline) await delay(20);
    const result = observations.get(revision);
    if (!result) throw new Error(`No captured compositor frame for revision ${revision}`);
    return result;
  }
  try {
    await page.evaluate(() => window.benchmark.enableMarker());
    await session.send("Page.startScreencast", { format: "jpeg", quality: 75, maxWidth: width, maxHeight: height, everyNthFrame: 1 });
    let previous = await waitForRevision(baseline);
    for (let i = 0; i < (smoke ? 2 : 8); i++) {
      const edit = await page.evaluate(() => window.benchmark.toggleBlock());
      const first = await waitForRevision(edit.revision);
      const capture = {
        ...edit, capture: first, previousColor: previous.color, colorDelta: colorDelta(previous.color, first.color),
        frames: (first.frame - edit.firstFrame + 65536) % 65536 + 1, millis: first.time - edit.time,
      };
      record.edits.push(capture);
      if (capture.colorDelta < 12 || !Number.isFinite(capture.millis) || capture.millis < 0) {
        throw new Error(`Edit image or timing could not be confirmed: ${JSON.stringify(capture)}`);
      }
      previous = first;
      await delay(55);
    }
  } finally {
    await session.send("Page.stopScreencast").catch(() => {});
    await session.detach().catch(() => {});
    for (const [revision, picture] of Object.entries(captures)) {
      await writeFile(out(`${label}-edit-${revision}.jpg`), picture);
    }
  }
}

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.floor(sorted.length / 2)];
}

function onAdapter(host, adapter) {
  return host.gpu?.find(row => row.Name.toLowerCase().includes(adapter.Luid.toLowerCase()));
}

async function withDeadline(operation, description, timeout = 90000) {
  let timer;
  try {
    return await Promise.race([operation, new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error(`${description} timed out`)), timeout);
    })]);
  } finally { clearTimeout(timer); }
}

try {
  for (const vendor of onlyGpu ? [onlyGpu] : ["nvidia", "intel"]) {
    for (const variant of ["A", "B"]) {
      for (const light of smoke ? [0] : uncapped ? [1] : [0, 1, 2]) {
          const label = `${vendor}-${variant}-${light}`;
          const record = { vendor, variant, light, errors: [], warnings: [], status: "started" };
          cases.push(record);
          let browser;
          try {
            const launchArgs = ["--enable-webgpu-developer-features", "--window-position=-2410,-860", "--window-size=2000,1200"];
            if (vendor === "nvidia") launchArgs.push("--force-high-performance-gpu");
            if (uncapped) launchArgs.push("--disable-frame-rate-limit");
            browser = await chromium.launch({
              executablePath: chrome, headless: false, args: launchArgs,
              ignoreDefaultArgs: ["--enable-unsafe-swiftshader"], chromiumSandbox: true,
            });
            const browserSession = await browser.newBrowserCDPSession();
            const { gpu } = await browserSession.send("SystemInfo.getInfo");
            hardware.push({ label, vendor, browser: browser.version(), launchArgs,
              devices: gpu.devices, glRenderer: gpu.auxAttributes.glRenderer, webgpuStatus: gpu.featureStatus.webgpu });
            const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 1 });
            const page = await context.newPage();
            page.on("pageerror", error => record.errors.push(error.message));
            page.on("console", message => {
              if (message.type() === "error" && !message.text().includes("404")) record.errors.push(message.text());
              if (message.type() === "warning" && !record.warnings.includes(message.text())) record.warnings.push(message.text());
            });
            await page.goto(`http://127.0.0.1:${server.address().port}/idle`);
            const idle = await page.evaluate(async () => {
              const frames = [];
              for (let index = 0; index < 60; index++) frames.push(await new Promise(requestAnimationFrame));
              return { frames, screenX, screenY, outerWidth, outerHeight,
                screenWidth: screen.width, screenHeight: screen.height, dpr: devicePixelRatio };
            });
            const idleDeltas = idle.frames.slice(1).map((value, index) => value - idle.frames[index]);
            hardware.at(-1).idle = { ...idle, median: median(idleDeltas), cadenceHz: 1000 / median(idleDeltas) };
            const { processInfo } = await browserSession.send("SystemInfo.getProcessInfo");
            const gpuPid = processInfo.find(process => process.type.toLowerCase() === "gpu")?.id;
            if (!gpuPid) throw new Error("Chrome GPU process PID unavailable");
            record.gpuPid = gpuPid;
            record.baseline = await hostSample(gpuPid);
            await page.goto(`http://127.0.0.1:${server.address().port}/?variant=${variant}&light=${light}`);
            await page.waitForFunction(() => window.benchmark || window.benchmarkError, { }, { timeout: 45000 });
            record.info = await page.evaluate(() => {
              if (window.benchmarkError) throw new Error(window.benchmarkError);
              return window.benchmark.info;
            });
            if (record.info.adapterInfo.vendor !== vendor || record.info.adapterInfo.isFallbackAdapter) {
              throw new Error(`Unexpected WebGPU adapter: ${JSON.stringify(record.info.adapterInfo)}`);
            }
            const adapter = dxgi.find(item => item.Device === record.info.adapterInfo.device);
            if (!adapter) throw new Error("WebGPU device does not map to a DXGI adapter");
            await page.waitForFunction(() => window.benchmark.status().completed >= 15, {}, { timeout: 35000 });
            record.before = await hostSample(gpuPid);
            const cpuBefore = nowCpu();
            await delay(500);
            const cpuStart = nowCpu();
            record.performance = await withDeadline(
              page.evaluate(count => window.benchmark.measure(count), smoke ? 30 : 240), "Frame sample");
            const cpuEnd = nowCpu();
            await delay(500);
            record.cpu = { before: cpuLoad(cpuBefore, cpuStart), during: cpuLoad(cpuStart, cpuEnd), after: cpuLoad(cpuEnd, nowCpu()) };
            record.after = await hostSample(gpuPid);
            record.wddm = {
              luid: adapter.Luid, baseline: onAdapter(record.baseline, adapter),
              before: onAdapter(record.before, adapter), after: onAdapter(record.after, adapter),
            };
            if (!record.wddm.before || !record.wddm.after) record.errors.push("No WDDM sample for the selected adapter");
            record.screen = await page.evaluate(() => ({
              width: innerWidth, height: innerHeight, dpr: devicePixelRatio, hidden: document.hidden,
              screenX, screenY, outerWidth, outerHeight,
            }));
            if (record.performance.hidden || record.screen.hidden) throw new Error("Page was hidden");
            if (record.performance.gpuMs.some(ms => !Number.isFinite(ms) || ms < 0)) {
              throw new Error("Invalid GPU timestamps");
            }
            record.distance = await page.evaluate(() => window.benchmark.inspectDistance());
            await page.screenshot({ path: fileURLToPath(out(`${label}.png`)), scale: "css", timeout: 20000 });
            try {
              await withDeadline(observeGpuEdits(page, record), "Canvas edit sample");
              await observeEdits(page, record.info.editPixel, label, record);
            } catch (error) {
              record.errors.push(error.message);
            }
            record.endState = await page.evaluate(() => window.benchmark.status());
            if (record.endState.fatal) throw new Error(record.endState.fatal);
            record.status = record.errors.length ? "partial" : "ok";
          } catch (error) {
            record.errors.push(error.message);
            record.status = "failed";
          } finally {
            await browser?.close();
            await persist();
            const times = record.performance?.times;
            const fps = times ? (times.length - 1) * 1000 / (times.at(-1) - times[0]) : null;
            console.log(JSON.stringify({ label, status: record.status, fps,
              maxDistance: record.distance?.maximum, gpuEdits: record.gpuEdits?.map(edit => edit.ticks),
              edits: record.edits?.map(edit => edit.frames), errors: record.errors }));
          }
      }
    }
  }
} finally {
  server.close();
  await persist();
}
process.exitCode = cases.some(record => record.status !== "ok") ? 1 : 0;
