import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const [stage, sourceArg, checkoutArg, baselineAppArg, lockArg] = process.argv.slice(2);
assert(["vorher", "nachher"].includes(stage) &&
  [sourceArg, checkoutArg, baselineAppArg, lockArg].every(value => value && path.isAbsolute(value)),
"node aufnahme.mjs vorher|nachher APP_ABSOLUT CHECKOUT_ABSOLUT BASIS_APP_ABSOLUT LOCK_ABSOLUT");
const source = path.resolve(sourceArg), baselineApp = path.resolve(baselineAppArg);
const checkout = path.resolve(checkoutArg), lock = path.resolve(lockArg);
const baseline = "a78e2053ccf6b9c4acc5b7eacf1d9f04b0f24ccf";
const root = path.dirname(fileURLToPath(import.meta.url));
const out = path.join(root, stage);
const require = createRequire(path.join(baselineApp, "package.json"));
const { chromium } = require("playwright");
const { createServer } = await import(pathToFileURL(require.resolve("vite")).href);
const { PNG } = require(path.join(path.dirname(require.resolve("playwright-core/package.json")), "lib/utilsBundle.js"));
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const git = args => execFileSync("git", args, { cwd: checkout, encoding: "utf8" }).trim();
const views = [
  { name: "lagune-start", terrain: "lagune" },
  { name: "lagune-vordergrund", terrain: "lagune", pose: { eye: [10, 8.5, 1], target: [12, 4.2, 16] } },
  { name: "lagune-ferne", terrain: "lagune", pose: { eye: [25, 9.5, 38], target: [129, 43, 580] } },
  ...["patch_01", "patch_02"].map(camera => ({ name: "wueste-" + camera, terrain: "wueste", camera })),
  { name: "stadt-uebersicht", terrain: "stadtblock" },
  { name: "lagune-referenz", terrain: "lagune", size: [1280, 720], pose: { eye: [30, 36, 8], target: [32, 3, 33], vfov: 28 }, reference: true },
  ...(stage === "nachher" ? [{ name: "farbchart", terrain: "lagune", chart: true }] : []),
];
const chromeArgs = ["--enable-webgpu-developer-features", "--force-high-performance-gpu",
  "--force-dark-mode", "--force-device-scale-factor=1", "--window-size=2000,1200"];
const settings = { quality: 2, waterTime: 12, width: 1920, height: 1080, queueLimit: 1, warmup: 12, settle: 7, samples: 100 };
const log = { stage, source, checkout, head: git(["rev-parse", "HEAD"]), baseline,
  started: new Date().toISOString(), settings, chromeArgs, views: {}, files: {} };
await mkdir(out, { recursive: false });
const save = () => writeFile(path.join(out, "messung.json"), JSON.stringify(log, null, 2) + "\n");

async function setup({ terrain, width, height, quality, waterTime, queueLimit, chart }) {
  const { createRenderer } = await import("/src/engine-v2/renderer.ts");
  const { initialView } = await import("/src/engine-v2/camera.ts");
  const { TerrainProjection } = await import("/src/engine-v2/terrain.ts");
  const { terrainSite } = await import("/src/engine-v2/terrains/sites.ts");
  const { cityView } = await import("/src/engine-v2/stadtblock/faelle.ts");
  const isCity = terrain === "stadtblock";
  const canvas = document.querySelector("canvas");
  canvas.style.width = width + "px";
  canvas.style.height = height + "px";
  let device, adapter, fatal, currentPosition;
  const requestAdapter = GPU.prototype.requestAdapter;
  GPU.prototype.requestAdapter = async function(options) {
    adapter = await requestAdapter.call(this, options);
    return adapter;
  };
  const configure = GPUCanvasContext.prototype.configure;
  GPUCanvasContext.prototype.configure = function(desc) {
    device = desc.device;
    return configure.call(this, { ...desc, usage: (desc.usage ?? GPUTextureUsage.RENDER_ATTACHMENT) | GPUTextureUsage.COPY_SRC });
  };
  if (isCity) {
    // Positions are copied after the timed series. Add COPY_SRC to the actual product attachment.
    const createTexture = GPUDevice.prototype.createTexture;
    GPUDevice.prototype.createTexture = function(desc) {
      return createTexture.call(this, desc.label === "Resolved surface positions" ?
        { ...desc, usage: desc.usage | GPUTextureUsage.COPY_SRC } : desc);
    };
    const views = new WeakMap(), groups = new WeakMap(), resolves = new WeakSet();
    const createView = GPUTexture.prototype.createView;
    GPUTexture.prototype.createView = function(desc) {
      const view = createView.call(this, desc);
      if (this.label === "Resolved surface positions") views.set(view, this);
      return view;
    };
    const createGroup = GPUDevice.prototype.createBindGroup;
    GPUDevice.prototype.createBindGroup = function(desc) {
      const entries = Array.from(desc.entries);
      const group = createGroup.call(this, { ...desc, entries });
      const output = views.get(entries.find(entry => entry.binding === 7)?.resource);
      if (output) groups.set(group, output);
      return group;
    };
    const begin = GPUCommandEncoder.prototype.beginComputePass;
    GPUCommandEncoder.prototype.beginComputePass = function(desc) {
      const pass = begin.call(this, desc);
      if (desc?.label === "Resolve surface positions") resolves.add(pass);
      return pass;
    };
    const setBindGroup = GPUComputePassEncoder.prototype.setBindGroup;
    GPUComputePassEncoder.prototype.setBindGroup = function(...args) {
      if (resolves.has(this)) currentPosition = groups.get(args[1]);
      return setBindGroup.apply(this, args);
    };
  }
  const site = !isCity && terrainSite(terrain);
  const seed = site ? site.defaultSeed : 17845293;
  const renderer = await createRenderer(canvas, true, message => { fatal = message; }, "high-performance", false,
    { quality, queueLimit, ...(chart ? { colorChart: true } : {}) },
    site ? seed : undefined, site ? terrain : undefined, undefined, isCity);
  const worker = new Worker("/src/engine-v2/simulation.worker.ts", { type: "module" });
  try {
    const changes = await new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(Error("Kernstart überschreitet 75 Sekunden")), 75_000);
      worker.onerror = event => { clearTimeout(timer); reject(Error(event.message)); };
      worker.onmessage = ({ data }) => {
        if (data.type === "ready") { clearTimeout(timer); resolve(data.changes); }
        if (data.type === "error") { clearTimeout(timer); reject(Error(data.message)); }
      };
      worker.postMessage({ type: "start", terrain, seed, haufenCount: 200, measure: false,
        wasmUrl: location.origin + "/engine-v2/simd/hestia_core.js" });
    });
    const projection = new TerrainProjection(isCity);
    projection.apply(changes);
    renderer.updateTerrain(projection);
    if (changes.materialBlockKeys?.length) renderer.updateMaterialBlocks(changes);
    if (changes.bodyIds.length || changes.removedIds.length) renderer.updateBodies(changes);
  } finally { worker.terminate(); }

  let view;
  window.setView = ({ camera, pose }) => {
    const next = isCity ? cityView() : initialView(terrain, camera, width / height);
    if (pose) {
      next.eye.fromArray(pose.eye);
      next.forward.fromArray(pose.target).sub(next.eye).normalize();
      next.right.crossVectors(next.forward, next.up.set(0, 1, 0)).normalize();
      next.up.crossVectors(next.right, next.forward);
      if (pose.vfov !== undefined) next.tangent = Math.tan(pose.vfov * Math.PI / 360);
    }
    view = next;
    return { eye: view.eye.toArray(), forward: view.forward.toArray(), right: view.right.toArray(),
      up: view.up.toArray(), tangent: view.tangent, aspect: width / height };
  };

  function copyTexture(encoder, texture, pixelBytes) {
    if (texture.width !== width || texture.height !== height) throw Error("Falsche Texturgröße " + texture.label);
    const pitch = Math.ceil(width * pixelBytes / 256) * 256;
    const buffer = device.createBuffer({ size: pitch * height, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ });
    encoder.copyTextureToBuffer({ texture }, { buffer, bytesPerRow: pitch }, [width, height]);
    return async () => {
      await buffer.mapAsync(GPUMapMode.READ);
      const mapped = new Uint8Array(buffer.getMappedRange());
      const bytes = new Uint8Array(width * height * pixelBytes);
      for (let y = 0; y < height; y++) bytes.set(mapped.subarray(y * pitch, y * pitch + width * pixelBytes), y * width * pixelBytes);
      buffer.unmap();
      buffer.destroy();
      return bytes;
    };
  }
  async function encode(data) {
    const raster = new OffscreenCanvas(width, height);
    raster.getContext("2d").putImageData(new ImageData(new Uint8ClampedArray(data.buffer), width, height), 0, 0);
    return new Uint8Array(await (await raster.convertToBlob()).arrayBuffer()).toBase64();
  }
  window.draw = async (capture = false) => {
    await new Promise(resolve => requestAnimationFrame(resolve));
    const previousVisibility = capture && !isCity && !chart ? renderer.lagoonStats().plantVisibility : undefined;
    const { done, gpu } = renderer.render(view, { waterTime, inspect: capture && !isCity && !chart, exportLandMask: capture });
    let readImage, readPositions, format;
    if (capture) {
      const encoder = device.createCommandEncoder();
      const color = canvas.getContext("webgpu").getCurrentTexture();
      format = color.format;
      if (!["bgra8unorm", "rgba8unorm"].includes(format)) throw Error("Canvasformat " + format);
      readImage = copyTexture(encoder, color, 4);
      if (isCity) {
        if (currentPosition?.format !== "rgba32float") throw Error("Stadt-Positionen für Maske fehlen");
        readPositions = copyTexture(encoder, currentPosition, 16);
      }
      device.queue.submit([encoder.finish()]);
    }
    const [, timing] = await Promise.all([done, gpu]);
    if (fatal || !timing?.frameMs || canvas.width !== width || canvas.height !== height ||
        document.visibilityState !== "visible") throw Error(fatal ?? "Ungültiges GPU-Bild");
    if (!capture) return timing;
    const rgba = await readImage();
    if (format === "bgra8unorm") for (let i = 0; i < rgba.length; i += 4) [rgba[i], rgba[i + 2]] = [rgba[i + 2], rgba[i]];
    let labels, maskSource;
    if (readPositions) {
      const pos = new Float32Array((await readPositions()).buffer);
      labels = new Uint8Array(width * height);
      for (let i = 0; i < labels.length; i++) labels[i] = pos[i * 4 + 3] !== 0 ? 1 : 0;
      maskSource = "Stadt: sichtbare Nicht-Himmel-Geometrie aus der Positions-Textur, keine Pflanzengeometrie";
    } else if (!chart) {
      const until = performance.now() + 15_000;
      while (renderer.lagoonStats().plantVisibility === previousVisibility || !renderer.lagoonStats().plantVisibility?.landMask) {
        if (performance.now() > until) throw Error("Landmaske fehlt");
        await new Promise(resolve => setTimeout(resolve, 10));
      }
      const visibility = renderer.lagoonStats().plantVisibility;
      if (!visibility.complete) throw Error("Pflanzen-Sichtbarkeitsprobe unvollständig");
      labels = visibility.landMask;
      maskSource = "One-shot plant visibility der Szene";
    }
    const counts = [0, 0, 0];
    let maskPng;
    if (labels) {
      const pixels = new Uint8Array(width * height * 4);
      for (let i = 0; i < labels.length; i++) {
        const label = labels[i];
        counts[label]++;
        pixels[i * 4] = label === 1 ? 235 : 0;
        pixels[i * 4 + 1] = label === 2 ? 200 : label === 1 ? 140 : 0;
        pixels[i * 4 + 3] = 255;
      }
      maskPng = await encode(pixels);
    }
    return { png: await encode(rgba), maskPng, maskSource, counts, format };
  };
  window.sample = async count => {
    const samples = [];
    for (let i = 0; i < count; i++) samples.push(await window.draw());
    return samples;
  };
  window.validateFormats = async () => {
    const renderFormats = ["rgba16float", "rgba8unorm-srgb", "rgba8unorm", "bgra8unorm", "rgba32float",
      "r32float", "r32uint", "rg16float", "depth24plus", "depth32float"];
    const validate = async (format, usage) => {
      device.pushErrorScope("validation");
      const texture = device.createTexture({ format, size: [4, 4], usage });
      texture.createView();
      const error = await device.popErrorScope();
      texture.destroy();
      return { supported: error === null, validationError: error?.message ?? null };
    };
    const format = Object.fromEntries(await Promise.all(renderFormats.map(async name => [name,
      await validate(name, GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING)])));
    const hdr = await validate("rgba16float", GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING |
      GPUTextureUsage.COPY_SRC | GPUTextureUsage.STORAGE_BINDING);
    return { method: "GPUDevice.createTexture + createView + validation error scopes",
      renderAttachmentAndTextureBinding: format, hdrRgba16FloatWithCopySrcAndStorage: hdr };
  };
  const limits = object => Object.fromEntries(Object.keys(GPUSupportedLimits.prototype).map(name => [name, object[name]]));
  return { adapter: renderer.adapterInfo, adapterFeatures: [...adapter.features].sort(), adapterLimits: limits(adapter.limits),
    deviceFeatures: [...device.features].sort(), deviceLimits: limits(device.limits), userAgent: navigator.userAgent,
    stride: isCity ? 2 : renderer.lagoonStats().lightStride, seed, dpr: devicePixelRatio };
}

function savePng(name, encoded, dimensions) {
  const bytes = Buffer.from(encoded, "base64");
  const { width, height, data } = PNG.sync.read(bytes);
  assert.deepEqual([width, height], dimensions);
  return writeFile(path.join(out, name + ".png"), bytes).then(() => ({ path: name + ".png", sha256: sha(bytes), rgbaSha256: sha(data) }));
}

function measureChart(encoded) {
  const { width, height, data } = PNG.sync.read(Buffer.from(encoded, "base64"));
  const grays = [0,.001,.0031308,.006,.012,.018,.03,.05,.09,.125,.18,.25,.36,.5,.72,1,1.5,2,4,16];
  const colors = [[1,.18,.03],[.03,1,.18],[.18,.03,1],[.03,1,1],[1,.03,1],[1,1,.03]];
  const referenceByte = linear => {
    const x = linear * 2 ** -.5;
    const t = Math.min(1, x * (2.51 * x + .03) / (x * (2.43 * x + .59) + .14));
    return Math.round(255 * (t <= .0031308 ? 12.92 * t : 1.055 * t ** (1 / 2.4) - .055));
  };
  const fields = [...grays.map(g => [g,g,g]), ...colors].map(linear => ({
    linear, expected: linear.map(referenceByte), minRGB: [255,255,255], maxRGB: [0,0,0], maxError: 0, pixels: 0 }));
  for (let y=0; y<height; y++) for (let x=0; x<width; x++) {
    const field = fields[Math.floor(2*(y+.5)/height)*13 + Math.floor(13*(x+.5)/width)];
    for (let c=0; c<3; c++) {
      const actual = data[(y*width+x)*4+c];
      field.minRGB[c] = Math.min(field.minRGB[c],actual);
      field.maxRGB[c] = Math.max(field.maxRGB[c],actual);
      field.maxError = Math.max(field.maxError,Math.abs(actual-field.expected[c]));
    }
    field.pixels++;
  }
  return fields;
}

let guard, guardError, server, browser;
try {
  const identity = ["package.json", "package-lock.json", "src/engine-v2/renderer.ts", "src/engine-v2/shaders.ts",
    "src/engine-v2/lagoonShaders.ts", "public/engine-v2/simd/hestia_core_bg.wasm", "vendor/rapier-phy01-migration2/package.json"];
  for (const file of identity) {
    const absolute = path.join(source, file);
    log.files[file] = { sha256: sha(await readFile(absolute)) };
    if (stage === "vorher") {
      const expected = git(["rev-parse", baseline + ":apps/weltraum-browser/" + file]);
      const actual = git(["hash-object", "--no-filters", absolute]);
      log.files[file].gitBlob = actual;
      assert.equal(actual, expected, file);
    }
  }
  log.harnessSha256 = sha(await readFile(fileURLToPath(import.meta.url)));
  guard = spawn("powershell.exe", ["-NoProfile", "-NonInteractive", "-File", path.join(baselineApp, "tests/engine-v2/host.ps1"),
    "-RunnerPid", String(process.pid), "-MainsLock", lock], { windowsHide: true });
  await new Promise((resolve, reject) => {
    let output = "";
    guard.stdout.on("data", chunk => {
      output += chunk;
      if (/^AC\s*$/m.test(output)) resolve();
      if (/^OFF\s*$/m.test(output)) guardError = Error("Netzbetrieb unterbrochen");
    });
    guard.stderr.on("data", chunk => process.stderr.write(chunk));
    guard.once("error", reject);
    guard.once("exit", code => {
      guardError = Error("Messsperre beendet: " + code);
      reject(guardError);
    });
  });
  log.powerAndLock = { power: "AC", lock };
  server = await createServer({ root: source, configFile: false, cacheDir: path.join(source, "node_modules/.vite-bild-1"),
    optimizeDeps: { noDiscovery: true, include: ["three"] }, server: { host: "127.0.0.1", port: 0, hmr: false, watch: null },
    plugins: [{ name: "bild-1-capture", configureServer(vite) {
      vite.middlewares.use("/bild-1-capture", (_req, res) => {
        res.setHeader("Content-Type", "text/html");
        res.end('<!doctype html><meta name="color-scheme" content="dark"><style>html,body{background:#17191b;margin:0;overflow:hidden}canvas{display:block}</style><canvas></canvas>');
      });
    } }] });
  await server.listen();
  const url = "http://127.0.0.1:" + server.httpServer.address().port + "/bild-1-capture";
  browser = process.env.BILD1_CHROME_CDP ? await chromium.connectOverCDP(process.env.BILD1_CHROME_CDP) :
    await chromium.launch({ channel: "chrome", headless: false, args: chromeArgs, ignoreDefaultArgs: ["--enable-unsafe-swiftshader"],
      chromiumSandbox: true });
  log.browser = browser.version();
  log.browserLaunch = process.env.BILD1_CHROME_CDP ? "external Chrome CDP" : "Playwright headed Chrome";
  const timedResults = Object.entries(settings).filter(([name]) => ["warmup", "settle", "samples"].includes(name));
  for (const variant of views) {
    if (guardError) throw guardError;
    const [width, height] = variant.size ?? [settings.width, settings.height];
    const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
    const pageErrors = [];
    page.on("pageerror", error => pageErrors.push(String(error)));
    try {
      await page.goto(url);
      const adapter = await page.evaluate(setup, { ...settings, ...variant, width, height });
      assert.match(adapter.adapter.vendor, /^(amd|0x1002)$/i);
      assert.equal(adapter.adapter.device.toLowerCase(), "0x744c");
      assert.match(adapter.adapter.description, /Radeon RX 7900 XTX/i);
      assert.equal(adapter.adapter.isFallbackAdapter, false);
      assert.equal(adapter.adapter.timestampQuery, true);
      assert.equal(adapter.dpr, 1);
      assert.equal(adapter.stride, 2);
      const pose = await page.evaluate(variant => window.setView(variant), variant);
      const samples = [];
      for (const [phase, count] of timedResults) {
        const batch = await page.evaluate(count => window.sample(count), count);
        if (phase === "samples" && !variant.reference && !variant.chart) samples.push(...batch);
        if (phase === "settle" && (variant.reference || variant.chart)) break;
      }
      const { png, maskPng, ...evidence } = await page.evaluate(() => window.draw(true));
      assert.deepEqual(pageErrors, []);
      const image = await savePng(variant.name, png, [width, height]);
      const mask = maskPng && await savePng(variant.name + "-maske", maskPng, [width, height]);
      if (mask) {
        assert.equal(evidence.counts.reduce((sum, n) => sum + n, 0), width * height);
        assert(evidence.counts[1] > 0);
        assert(variant.terrain === "stadtblock" ? evidence.counts[2] === 0 : evidence.counts[2] > 0);
      }
      const times = samples.map(sample => sample.frameMs).sort((a, b) => a - b);
      const p95GpuMs = times.length ? times[Math.ceil(.95 * times.length) - 1] : null;
      if (times.length) assert(times.length === settings.samples && times.every(ms => Number.isFinite(ms) && ms > 0));
      log.views[variant.name] = { width, height, ...variant, pose, ...adapter, ...evidence, image, mask, p95GpuMs, samples };
      if (variant.chart) {
        log.chartFields = measureChart(png);
        assert(log.chartFields.every(f => f.pixels > 0 && f.maxError <= 1), "Prüfbild außerhalb der RGB8-Toleranz");
      }
      if (variant.name === "lagune-start") log.formats = await page.evaluate(() => window.validateFormats());
      await save();
      console.log(variant.name, width + "x" + height, p95GpuMs, evidence.counts);
    } finally { await page.close(); }
  }
  if (guardError) throw guardError;
  log.status = "PASS";
} catch (error) {
  log.status = "FAIL";
  log.error = error.stack;
  throw error;
} finally {
  await browser?.close();
  await server?.close();
  guard?.kill();
  log.ended = new Date().toISOString();
  await save();
}
