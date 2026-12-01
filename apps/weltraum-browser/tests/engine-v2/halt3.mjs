import assert from "node:assert/strict";
import { execFile, execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { access, mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { parseArgs, promisify } from "node:util";
import { chromium } from "@playwright/test";
import { createServer } from "vite";
import { snapshotTerrain } from "./bodenfarben.mjs";

const { values, positionals: [gpu, tag, mode = "gpu"], positionals } = parseArgs({ allowPositionals: true, options: {
  lock: { type: "string" }, case: { type: "string" }, "allow-background-cpu": { type: "boolean", default: false },
  bilderprobe: { type: "boolean", default: false }, zielbild: { type: "string" }, "blast-cell": { type: "string" },
  "baseline-terrain": { type: "string" }, fels: { type: "boolean" },
} });
const seed = 17845293;
if (values["baseline-terrain"]) {
  assert(positionals.length === 0, "--baseline-terrain erwartet nur einen Binärpfad.");
  const baselineApp = fileURLToPath(new URL("../../", import.meta.url));
  const baselineServer = await createServer({ root: baselineApp, configFile: false, server: { middlewareMode: true, hmr: false, ws: false },
    optimizeDeps: { noDiscovery: true, include: ["three"] } });
  try {
    const [{ TerrainProjection }, wasm] = await Promise.all([
      baselineServer.ssrLoadModule("/src/engine-v2/terrain.ts"),
      import(pathToFileURL(path.join(baselineApp, "public/engine-v2/simd/hestia_core.js")).href),
    ]);
    const binary = await readFile(path.resolve(values["baseline-terrain"]));
    wasm.initSync({ module: await readFile(path.join(baselineApp, "public/engine-v2/simd/hestia_core_bg.wasm")) });
    const world = wasm.World.lagoon(BigInt(seed), new Uint8Array(binary));
    const changes = world.take_changes();
    const blockKeys = changes.block_keys(), blockBits = changes.block_bits();
    const projection = new TerrainProjection();
    projection.apply({ blockKeys, blockBits });
    console.log(JSON.stringify({ source: path.resolve(values["baseline-terrain"]), seed,
      ...snapshotTerrain(projection, new Map()) }, null, 2));
  } finally { await baselineServer.close(); }
  process.exit(0);
}
const adapters = { rtx: ["0x2db9", /RTX PRO 500/i], arc: ["0x7d51", /Arc.*Pro 140T/i], rx: ["0x744c", /RX 7900 XTX/i] };
assert(Object.hasOwn(adapters, gpu) && /^[a-z0-9][a-z0-9-]{2,59}$/.test(tag ?? "") && positionals.length <= 3,
  "Aufruf: node tests/engine-v2/halt3.mjs rx|rtx|arc LAUFNAME [gpu|core|route|boden] [--lock ABSOLUT] [--case 1920x1080:3]");
assert(["gpu", "core", "route", "boden"].includes(mode), "Unbekannter Messmodus.");
assert(!values["allow-background-cpu"] || mode === "core", "--allow-background-cpu gilt für den Kernlauf.");
const blastCell = values["blast-cell"]?.split(",").map(Number) ?? [96, 38, 336];
assert(!values["blast-cell"] || (mode === "core" && blastCell.length === 3 && blastCell.every(Number.isSafeInteger)),
  "--blast-cell gilt im Kernmodus und erwartet x,y,z als ganze Zahlen.");
const groundTest = mode === "boden", picturesOnly = values.bilderprobe;
assert(!values.fels || groundTest, "--fels gehört zur Bodenmessung.");
assert(!groundTest || gpu === "rx", "Bodenmessung auf der RX ausführen.");
assert(!picturesOnly || (groundTest && /^1920x1080:[23]$/.test(values.case ?? "")), "Für die Bilderprobe einen 1080p-Bodenmessfall wählen.");
assert(!values.zielbild || groundTest, "--zielbild gehört zur Bodenmessung.");
const quietLimit = 10;
const fixedCount = 100, driveCount = 100;
const blastStep = 45, lastStep = 300;
const sizes = [[1920, 1080], ...(groundTest ? [] : [[2560, 1440]]), ...(gpu === "rx" ? [[3840, 2160]] : [])];
const cases = sizes.flatMap(([width, height]) => (groundTest ? [2, 3] : [1, 2, 3]).map(quality => ({ width, height, quality })));
const selected = cases.filter(({ width, height, quality }) => !values.case || values.case === `${width}x${height}:${quality}`);
assert(selected.length > 0 && (!values.case || mode === "gpu" || groundTest), "Unbekannter Messfall.");

const app = fileURLToPath(new URL("../../", import.meta.url));
const root = path.resolve(app, "../..");
const git = (...args) => execFileSync("git", args, { cwd: root, encoding: "utf8", windowsHide: true }).trim();
const lock = values.lock ?? path.resolve(git("rev-parse", "--path-format=absolute", "--git-common-dir"), "../.hestia-engine-v2-2.1-measure.lock");
assert(path.isAbsolute(lock), "Messsperre muss ein absoluter Pfad sein.");
const output = path.join(root, "docs/hestia/engine-v2/phase-3/3.1/messungen", tag);
await mkdir(path.dirname(output), { recursive: true });
await mkdir(output);
const portablePwsh = "C:/IFI_SourceCode/Utils/PowerShell/pwsh.exe";
const pwsh = await access(portablePwsh).then(() => portablePwsh, () => "powershell.exe");
const hostArgs = ["-NoProfile", "-NonInteractive", "-File", fileURLToPath(new URL("host.ps1", import.meta.url)),
  "-RunnerPid", String(process.pid), "-CheckIdleMcpBrowser"];
const exec = promisify(execFile);
const delay = ms => new Promise(resolve => setTimeout(resolve, ms));
const record = { tag, gpu, mode, picturesOnly, seed, lock, head: git("rev-parse", "HEAD"), status: "RUNNING", startedUtc: new Date().toISOString(),
  session: process.env.SESSIONNAME ?? null, host: [], cases: [] };
const save = () => writeFile(path.join(output, "messung.json"), JSON.stringify(record, null, 2));

let server, monitor, powerError;
async function lockMains() {
  monitor = spawn(pwsh, [...hostArgs, "-MainsLock", lock], { cwd: app, windowsHide: true });
  await new Promise((resolve, reject) => {
    let stdout = "", stderr = "";
    monitor.stderr.on("data", chunk => { stderr += chunk; });
    monitor.stdout.on("data", chunk => {
      stdout += chunk;
      if (/^OFF\s*$/m.test(stdout)) {
        powerError = Error("Netzbetrieb unterbrochen oder unbekannt.");
        reject(powerError);
      } else if (/^AC\s*$/m.test(stdout)) resolve();
    });
    monitor.once("error", error => { powerError = error; reject(error); });
    monitor.once("exit", code => {
      powerError ??= Error(`Messsperre oder Netzbetrieb beendet (${code}). ${stderr.trim()}`);
      reject(powerError);
    });
  });
}

async function hostSample(phase, quiet = false) {
  const { stdout } = await exec(pwsh, hostArgs, { cwd: app, windowsHide: true, timeout: 15_000 });
  const sample = { phase, ...JSON.parse(stdout) };
  record.host.push(sample);
  if (powerError) throw powerError;
  assert(sample.power.read && sample.power.acLineStatus === 1, `${phase}: Netzbetrieb fehlt.`);
  const foreign = sample.processes.filter(proc => !proc.own && ["chrome", "benchmark"].includes(proc.kind) && proc.pid !== process.ppid);
  assert(foreign.length === 0, `${phase}: andere Chrome- oder Messprozesse: ${JSON.stringify(foreign)}`);
  assert(Number.isFinite(sample.backgroundCpuPercent), `${phase}: CPU-Fremdlast unbekannt.`);
  if (quiet) assert(sample.backgroundCpuPercent < quietLimit, `${phase}: ${sample.backgroundCpuPercent} % CPU-Fremdlast.`);
  return sample;
}

function verifyAdapter(adapter) {
  const [id, description] = adapters[gpu];
  assert.equal(adapter.isFallbackAdapter, false, JSON.stringify(adapter));
  assert.equal(adapter.device.toLowerCase(), id, JSON.stringify(adapter));
  assert.match(adapter.description, description);
}

async function withPage(width, height, usePage) {
  const browser = await chromium.launch({ channel: "chrome", headless: false,
    args: ["--enable-webgpu-developer-features", "--force-device-scale-factor=1", "--start-maximized",
      ...(gpu === "arc" ? [] : ["--force-high-performance-gpu"])],
  });
  const deadline = groundTest ? setTimeout(() => { void browser.close().catch(() => {}); }, 90_000) : undefined;
  try {
    const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
    await page.bringToFront();
    await usePage(page, browser.version());
  } finally {
    clearTimeout(deadline);
    await browser.close();
  }
}

function timeStats(samples) {
  const fields = ["frameMs", "rasterMs", "plantsMs", "resolveMs", "halfLightMs", "composeMs", "waterMs"];
  return Object.fromEntries(fields.map(field => {
    const values = samples.map(sample => sample[field]).sort((a, b) => a - b);
    assert(values.every(value => Number.isFinite(value) && value >= 0), `GPU-Timestamp fehlt: ${field}`);
    return [field, { p95: values[Math.ceil(values.length * 0.95) - 1], max: values.at(-1) }];
  }));
}

function gpuMemory(sample) {
  const rows = sample.gpuRows;
  if (!rows.length) return null;
  return { dedicatedBytes: rows.reduce((sum, row) => sum + Number(row.DedicatedUsage), 0),
    sharedBytes: rows.reduce((sum, row) => sum + Number(row.SharedUsage), 0), rows };
}

async function measureGpu(base, item) {
  const { width, height, quality } = item;
  const label = `${width}x${height}-stufe${quality}`;
  const display = record.host[0].displays.find(row => row.CurrentHorizontalResolution && row.CurrentVerticalResolution);
  const previewScale = width > display?.CurrentHorizontalResolution || height > display?.CurrentVerticalResolution
    ? Math.min(display.CurrentHorizontalResolution / width, (display.CurrentVerticalResolution - 132) / height) : 1;
  item.previewScale = previewScale;
  await withPage(width, height, async (page, browser) => {
    item.browser = browser;
    await page.goto(`${base}/halt3-blank`);
    const adapter = await page.evaluate(async ({ width, height, quality, gpu, seed, previewScale, groundTest }) => {
      const { createRenderer } = await import("/src/engine-v2/renderer.ts");
      const { initialView } = await import("/src/engine-v2/camera.ts");
      const { TerrainProjection } = await import("/src/engine-v2/terrain.ts");
      const canvas = document.createElement("canvas");
      document.title = `Lagune · Stufe ${quality} · ${width} × ${height}`;
      canvas.style.cssText = `display:block;width:${width}px;height:${height}px;transform:scale(${previewScale});transform-origin:top left`;
      document.body.style.overflow = "hidden";
      document.body.append(canvas);
      let fatal;
      const renderer = await createRenderer(canvas, true, message => { fatal = message; },
        gpu === "arc" ? undefined : "high-performance", false, { quality, queueLimit: 1 }, seed);
      const worker = new Worker("/src/engine-v2/simulation.worker.ts", { type: "module" });
      const projection = new TerrainProjection();
      try {
        const changes = await new Promise((resolve, reject) => {
          const timer = setTimeout(() => reject(Error("Lagunen-Kern startet nicht.")), 45_000);
          worker.onerror = event => { clearTimeout(timer); reject(Error(event.message)); };
          worker.onmessage = ({ data }) => {
            if (data.type === "error") { clearTimeout(timer); reject(Error(data.message)); }
            if (data.type === "ready") { clearTimeout(timer); resolve(data.changes); }
          };
          worker.postMessage({ type: "start", terrain: "lagune", seed, haufenCount: 200, measure: false,
            wasmUrl: `${location.origin}/engine-v2/simd/hestia_core.js` });
        });
        projection.apply(changes);
        renderer.updateTerrain(projection);
      } finally { worker.terminate(); }
      function camera(index, pose) {
        const view = initialView("lagune");
        if (pose) view.eye.fromArray(pose.eye);
        if (!pose && index === 0) return view;
        if (!pose) {
          view.eye.x += index * .027;
          view.eye.y += .3 * Math.sin(index * .021);
          view.eye.z += index * .014;
        }
        view.forward.fromArray(pose?.target ?? [13 + index * .045, 5.1, 54]).sub(view.eye).normalize();
        view.right.crossVectors(view.forward, view.up.set(0, 1, 0)).normalize();
        view.up.crossVectors(view.right, view.forward);
        return view;
      }
      let timerFrames = 0;
      function nextFrame() {
        return new Promise(resolve => {
          const frame = requestAnimationFrame(() => { clearTimeout(timer); resolve(); });
          const timer = groundTest ? setTimeout(() => {
            cancelAnimationFrame(frame);
            timerFrames++;
            resolve();
          }, 75) : undefined;
        });
      }
      async function draw(view, inspect = false, waterTime) {
        await nextFrame();
        const { done, gpu } = renderer.render(view, { inspect, waterTime, exportLandMask: inspect && groundTest });
        let timer;
        const deadline = new Promise((_, reject) => {
          timer = setTimeout(() => reject(Error("GPU-Bild nach 10 Sekunden noch offen.")), 10_000);
        });
        const [, timing] = await Promise.race([Promise.all([done, gpu]), deadline]).finally(() => clearTimeout(timer));
        if (fatal) throw Error(fatal);
        if (canvas.width !== width || canvas.height !== height) throw Error(`G-Puffer ${canvas.width} × ${canvas.height}`);
        if (!timing?.frameMs) throw Error("GPU-Timestamp fehlt.");
        return timing;
      }
      window.__halt3 = {
        stats: renderer.lagoonStats,
        timerFrames: () => timerFrames,
        async sample(count, moving) {
          const samples = [];
          for (let i = 0; i < count; i++) samples.push(await draw(camera(moving ? i + 1 : 0)));
          return samples;
        },
        async picture(pose) {
          const previous = renderer.lagoonStats().plantVisibility;
          const view = camera(0, pose);
          for (let i = 0; i < 7; i++) await draw(view, i === 6, 12);
          const until = performance.now() + 10_000;
          while (renderer.lagoonStats().plantVisibility === previous) {
            if (fatal) throw Error(fatal);
            if (performance.now() > until) throw Error("Pflanzen-ID-Probe fehlt.");
            await nextFrame();
          }
        },
      };
      return renderer.adapterInfo;
    }, { width, height, quality, gpu, seed, previewScale, groundTest });
    item.adapter = adapter;
    verifyAdapter(adapter);
    assert(adapter.timestampQuery, "Adapter bietet keine WebGPU-Timestamps.");
    if (groundTest) console.log(`${label}: RX-Adapter bereit.`);
    await page.evaluate(() => window.__halt3.sample(12, false));
    item.lagoon = await page.evaluate(() => window.__halt3.stats());
    assert.equal(item.lagoon.lightStride, [0, 4, 2, 1][quality]);
    assert.equal(item.lagoon.shadowResolution, [0, 1024, 2048, 4096][quality]);
    if (!picturesOnly) {
      item.fixed = await page.evaluate(count => window.__halt3.sample(count, false), fixedCount);
      item.memoryFixed = gpuMemory(await hostSample(`${label}-fest`));
      if (groundTest) console.log(`${label}: feste Kamera erfasst.`);
      item.drive = await page.evaluate(count => window.__halt3.sample(count, true), driveCount);
      item.memoryDrive = gpuMemory(await hostSample(`${label}-fahrt`));
      item.summary = { fixed: timeStats(item.fixed), drive: timeStats(item.drive) };
    }
    if (width === 1920 && quality >= 2) {
      const views = { start: null,
        vordergrund: { eye: [10, 8.5, 1], target: [12, 4.2, 16] },
        ferne: { eye: [25, 9.5, 38], target: [129, 43, 580] },
      };
      item.images = [];
      for (const [view, pose] of Object.entries(views)) {
        await page.evaluate(pose => window.__halt3.picture(pose), pose);
        const name = `${view}-stufe-${quality}.png`;
        const screenshot = await page.locator("canvas").screenshot({ path: path.join(output, name), style: "canvas {transform:none!important}" });
        const visibility = await page.evaluate(() => {
          const { landMask, ...stats } = window.__halt3.stats().plantVisibility;
          return stats;
        });
        const image = { view, pose, name, visibility };
        item.images.push(image);
        assert(visibility.complete, `${view}: unzugeordnete Pflanzenpixel.`);
        if (groundTest) {
          const { maskPng, ...colors } = await page.evaluate(async png => {
            const { decodePhoto, groundColors } = await import("/tests/engine-v2/bodenfarben.mjs");
            return groundColors(await decodePhoto(png), window.__halt3.stats().plantVisibility.landMask);
          }, screenshot.toString("base64"));
          assert.equal(colors.plantPixels, visibility.plantPixels);
          const mask = name.replace(".png", "-maske.png");
          await writeFile(path.join(output, mask), Buffer.from(maskPng, "base64"));
          image.ground = { ...colors, mask };
        }
        await delay(1200);
      }
      const start = item.images[0].visibility;
      const close = item.images[1].visibility;
      const visibleIds = new Set(item.images.flatMap(({ visibility }) =>
        Object.keys(visibility.visibleTemplates).filter(id => visibility.visibleTemplates[id] > 0)));
      const denseCrowns = ["P05_v05", "P05_v06", "P20_v06", "P20_v07", "P22_v06", "P22_v07", "P24_v06", "P24_v07"];
      const plantShare = v => v.foregroundPlantPixels / (v.foregroundPlantPixels + v.foregroundGroundPixels);
      item.imageChecks = {
        startVariants: Object.values(start.visibleTemplates).filter(count => count > 0).length,
        startTrees: Object.entries(start.visibleTrees).filter(([id, count]) => count > 0 && !/^P(?:09|10)_/.test(id)).length,
        startForegroundShare: plantShare(start), closeForegroundShare: plantShare(close),
        missingDenseCrowns: denseCrowns.filter(id => !visibleIds.has(id)),
        farTrees: item.images[2].visibility.visibleDistantTrees,
      };
      if (values.zielbild && !record.referenceGround) {
        const source = await readFile(values.zielbild);
        const sha256 = createHash("sha256").update(source).digest("hex");
        assert.equal(sha256, "ed6611134e70f4552fd1644bbc43c758ad8bb32db8a3b3e3896bfb621d2a6e8f", "Zielbild 12463 stimmt nicht mit der freigegebenen Datei überein.");
        const { maskPng, ...colors } = await page.evaluate(async png => {
          const { decodePhoto, groundColors, referenceLandMask } = await import("/tests/engine-v2/bodenfarben.mjs");
          const photo = await decodePhoto(png);
          return groundColors(photo, referenceLandMask(photo));
        }, source.toString("base64"));
        const mask = "zielbild-12463-maske.png";
        await writeFile(path.join(output, mask), Buffer.from(maskPng, "base64"));
        record.referenceGround = { ...colors, sha256, mask };
      }
    }
    if (groundTest) item.timerFrames = await page.evaluate(() => window.__halt3.timerFrames());
  });
}

async function measureCore(base) {
  record.allowBackgroundCpu = values["allow-background-cpu"];
  await hostSample("kern-vorher", !record.allowBackgroundCpu);
  await withPage(1920, 1080, async (page, browser) => {
    record.browser = browser;
    await page.goto(`${base}/halt3-blank`);
    record.blast = { cell: blastCell, requestedAfterStep: blastStep - 1, lastStep };
    let running = true;
    const hostChecks = (async () => {
      for (let index = 1; running; index++) {
        await hostSample(`kern-waehrend-${index}`);
        await delay(500);
      }
    })();
    // Collect raw evidence even when a host sample falls outside the CPU limit.
    void hostChecks.catch(() => {});
    try {
      const core = await page.evaluate(async ({ seed, blastCell, blastStep, lastStep }) => {
        const { TerrainProjection } = await import("/src/engine-v2/terrain.ts");
        const { snapshotTerrain } = await import("/tests/engine-v2/bodenfarben.mjs");
        return new Promise((resolve, reject) => {
        document.title = "Lagune · Kernmessung";
        document.body.textContent = "Lagunen-Kern · Kugelexplosion";
        const steps = [];
        const projection = new TerrainProjection();
        const blocks = new Map();
        let before, afterBlast;
        const worker = new Worker("/src/engine-v2/simulation.worker.ts", { type: "module" });
        const timer = setTimeout(() => finish(Error("Kernmessung hat die Schrittgrenze nicht erreicht.")), 45_000);
        function finish(error) {
          clearTimeout(timer);
          worker.terminate();
          if (error) reject(error);
          else resolve(steps);
        }
        worker.onerror = event => finish(Error(event.message));
        worker.onmessage = ({ data }) => {
          if (data.type === "error") finish(Error(data.message));
          if (data.type === "ready") { projection.apply(data.changes); before = snapshotTerrain(projection, blocks); return; }
          if (data.type !== "step") return;
          const { startedAt, endedAt, report, edits, changes } = data;
          projection.apply(changes);
          const sample = { startedAt, endedAt, report, edits, blockUpdates: changes.blockKeys.length / 3 };
          steps.push(sample);
          if (edits.includes("sphere")) {
            afterBlast = snapshotTerrain(projection, blocks);
            sample.terrainAfterBlast = afterBlast;
          }
          if (report.step === blastStep - 1) worker.postMessage({ type: "edit", kind: "sphere", cell: blastCell });
          if (report.step === lastStep) {
            const after = snapshotTerrain(projection, blocks);
            clearTimeout(timer);
            worker.terminate();
            resolve({ before, afterBlast, after, steps });
          }
        };
        worker.postMessage({ type: "start", terrain: "lagune", seed, haufenCount: 200, measure: true,
          wasmUrl: `${location.origin}/engine-v2/simd/hestia_core.js` });
        });
      }, { seed, blastCell, blastStep, lastStep });
      record.terrain = { before: core.before, afterBlast: core.afterBlast, after: core.after };
      record.steps = core.steps;
    } finally { running = false; await hostChecks; }
    await hostSample("kern-nachher");
    record.coreBackgroundMax = Math.max(...record.host.filter(sample => sample.phase.startsWith("kern-"))
      .map(sample => sample.backgroundCpuPercent));
    record.coreQuiet = record.coreBackgroundMax < quietLimit;
    assert(record.coreQuiet || record.allowBackgroundCpu, "CPU-Fremdlast erreichte 10 %.");
    const blast = record.steps.find(sample => sample.edits.includes("sphere"));
    record.blast.actualStep = blast?.report.step;
    assert(blast && record.steps.some(sample => sample.report.step >= blast.report.step && sample.report.removedCells > 0 && sample.blockUpdates > 0),
      "Kugelexplosion änderte kein Gelände.");
  });
}

async function verifyRoute(base) {
  await withPage(1920, 1080, async (page, browser) => {
    record.browser = browser;
    let pageError;
    page.on("pageerror", error => { pageError = error; });
    for (const quality of [1, 2, 3, null]) {
      await page.goto(`${base}/?engineV2=lagune&measure=1&gpu=${gpu}${quality ? `&qualitaet=${quality}` : ""}`);
      try {
        await page.waitForFunction(() => ["ready", "error"].includes(document.querySelector("main.sprengplatz")?.dataset.state), null, { timeout: 45_000 });
      } catch (error) { throw pageError ?? error; }
      const result = await page.evaluate(() => {
        const measured = window.__engineV2;
        return { adapter: measured.adapter, fatal: measured.fatal, quality: measured.quality, lagoon: measured.lagoon,
          state: document.querySelector("main.sprengplatz")?.dataset.state,
          status: document.querySelector(".sprengplatz-controls output")?.textContent };
      });
      record.cases.push(result);
      assert.equal(result.state, "ready", result.fatal);
      verifyAdapter(result.adapter);
      assert.equal(result.lagoon.quality, result.quality.effective);
      if (quality) assert.equal(result.quality.effective, quality);
      else assert(result.quality.reason === "gpu-probe" && result.quality.probeGpuMs.length === 5, "GPU-Automatik nicht ausgeführt.");
    }
  });
}

try {
  const source = path.join(app, "src/engine-v2");
  const inputs = (await readdir(source)).filter(file => /\.(ts|bin|json)$/.test(file));
  inputs.push("../../public/engine-v2/simd/hestia_core.js", "../../public/engine-v2/simd/hestia_core_bg.wasm");
  record.sha256 = Object.fromEntries(await Promise.all(inputs.map(async file =>
    [file, createHash("sha256").update(await readFile(path.resolve(source, file))).digest("hex")])));
  await lockMains();
  await hostSample("start");
  server = await createServer({ root: app, configFile: false, cacheDir: "node_modules/.vite-halt3",
    optimizeDeps: { noDiscovery: true, include: ["three"] }, server: { host: "127.0.0.1", port: 0, hmr: false }, plugins: [{
      name: "halt3-test", configureServer(vite) {
        vite.middlewares.use("/halt3-blank", (_request, response) => {
          response.setHeader("Content-Type", "text/html; charset=utf-8");
          response.end('<!doctype html><meta charset="utf-8"><title>Bildhalt 3</title><body style="margin:0"></body>');
        });
      },
    }],
  });
  await server.listen();
  const base = `http://127.0.0.1:${server.httpServer.address().port}`;
  if (mode === "core") await measureCore(base);
  else if (mode === "route") await verifyRoute(base);
  else {
    for (const params of selected) {
      const item = { ...params, status: "RUNNING" };
      record.cases.push(item);
      await save();
      try { await measureGpu(base, item); item.status = "PASS"; }
      catch (error) { item.status = "FAIL"; item.error = String(error); }
      console.log(`${item.width}x${item.height} Stufe ${item.quality} ${item.status}${item.error ? ` ${item.error}` : ""}`);
      await save();
    }
    if (values.fels) {
      record.rockTargets = record.cases.flatMap(({ quality, images }) => {
        const start = images?.find(image => image.view === "start")?.ground;
        if (!start) return [];
        const misses = [];
        if (!(start.plantShare >= .50 && start.plantShare <= .60)) misses.push("plantShare");
        if (!start.darkest.every((channel, index) => channel <= [115, 105, 92][index])) misses.push("darkest");
        if (!(start.groundTexture.nearest.meanAbsoluteDifferenceSum >= .12)) misses.push("nearest.meanAbsoluteDifferenceSum");
        return [{ quality, misses }];
      });
    }
    assert(record.cases.every(item => item.status === "PASS"), "GPU-Messfälle fehlgeschlagen. Siehe messung.json.");
    for (const { quality, imageChecks: checks } of record.cases.filter(item => item.imageChecks)) {
      assert(checks.startVariants >= 25 && checks.startTrees >= 10, `Stufe ${quality}: zu wenige sichtbare Vorlagen.`);
      assert(checks.missingDenseCrowns.length === 0, `Stufe ${quality}: nicht sichtbare Kronen ${checks.missingDenseCrowns.join(", ")}.`);
      assert(checks.farTrees > 0, `Stufe ${quality}: keine sichtbaren Bäume in der Ferne.`);
    }
    if (groundTest && !picturesOnly) {
      for (const { quality, images } of record.cases.filter(item => item.images)) {
        const [start, close] = images;
        assert(start.ground.plantShare >= .50 && start.ground.plantShare <= .60, `Stufe ${quality}: Bewuchs im Startbild außerhalb von 50–60 %.`);
        assert(close.ground.plantShare >= .30 && close.ground.plantShare <= .45, `Stufe ${quality}: Bewuchs in der Nahaufnahme außerhalb von 30–45 %.`);
        assert(images.some(image => Object.entries(image.visibility.visibleTemplates)
          .some(([id, count]) => id.startsWith("P14_") && count > 0)), `Stufe ${quality}: Keine sichtbaren Ranken an Stufenkanten.`);
      }
    }
  }
  await hostSample("ende");
  if (record.rockTargets) {
    const failed = record.rockTargets.filter(target => target.misses.length);
    assert(!failed.length, `Felsziele im Startbild verfehlt: ${JSON.stringify(failed)}`);
  }
  record.status = record.coreQuiet === false ? "PASS_UNTER_LAST" : "PASS";
} catch (error) {
  record.status = "FAIL";
  record.error = String(error);
  console.error(record.error);
  process.exitCode = 1;
} finally {
  try { await server?.close(); }
  finally {
    monitor?.kill();
    record.endedUtc = new Date().toISOString();
    await save();
  }
}
