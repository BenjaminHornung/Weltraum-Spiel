import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { gzipSync } from "node:zlib";
import { createServer } from "vite";
import { chromium } from "@playwright/test";

const usage = "node tests/engine-v2/welt-fahrt.mjs <outfolder> <nebel|gewitter> <1080|1440|2160> <1|2|3|auto> <run>";
const [folder, weather, heightText, qualityRequest, run] = process.argv.slice(2);
assert(process.argv.slice(2).length === 5 && folder, usage);
assert(["nebel", "gewitter"].includes(weather), "Lage muss nebel oder gewitter sein");
assert(["1080", "1440", "2160"].includes(heightText), "Höhe muss 1080, 1440 oder 2160 sein");
assert(["1", "2", "3", "auto"].includes(qualityRequest), "Qualität muss 1, 2, 3 oder auto sein");
assert(/^[A-Za-z0-9._-]+$/.test(run ?? ""), "Laufkennung darf nur Buchstaben, Zahlen, Punkt, Unterstrich und Bindestrich enthalten");

const host = JSON.parse(process.env.HESTIA_WELT_HOST ?? "null");
assert(host, "HESTIA_WELT_HOST fehlt; welt-messen.ps1 muss Host, Strom und Bildschirmdaten bereitstellen");
assert.equal(host.power, "Online", "Messung nur am Netzteil");
assert.equal(host.remote, false, "Messung braucht eine lokale sichtbare Sitzung");
const screens = Array.isArray(host.screens) ? host.screens : host.screens ? [host.screens] : [];
const height = Number(heightText);
const width = Math.round(height * 16 / 9);
const screen = screens.find(item => item.CurrentRefreshRate >= 60);
assert(screen, "Kein lokaler Bildschirm mit mindestens 60 Hz");

const out = path.resolve(folder);
const filename = `fahrt-${weather}-${height}-q${qualityRequest}-lauf${run}.json.gz`;
const outputFile = path.join(out, filename);
const query = new URLSearchParams({
  engineV2: "lagune", measure: "1", simd: "1", kernThreads: "6", gpu: "rx",
  wetter: weather, uhr: "7.15", zeitraffer: "1", qualitaet: qualityRequest,
});
const server = await createServer({ server: { host: "127.0.0.1", port: 0, watch: null, hmr: false },
  cacheDir: "node_modules/.vite-welt-test", optimizeDeps: { noDiscovery: true, include: ["three"] } });
let browser;
let page;
const pageErrors = [];
try {
  await mkdir(out, { recursive: true });
  await server.listen();
  browser = await chromium.launch({ channel: "chrome", headless: false,
    args: ["--enable-webgpu-developer-features", "--force-high-performance-gpu", "--start-maximized"] });
  page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
  page.on("pageerror", error => pageErrors.push(error.message));
  const url = `http://127.0.0.1:${server.httpServer.address().port}/?${query}`;
  await page.goto(url);
  await page.bringToFront();
  await page.waitForFunction(() => window.__engineV2?.fatal ||
    (window.__engineV2?.quality && window.__engineV2.frames.length >= 130), null, { timeout: 120_000 });

  const ready = await page.evaluate(() => {
    const probe = window.__engineV2;
    const canvas = document.querySelector(".sprengplatz canvas");
    return {
      fatal: probe?.fatal,
      adapter: probe?.adapter,
      core: probe?.core,
      quality: probe?.quality,
      gpuBytes: probe?.lagoon?.gpuBytes,
      coreMemoryBytes: probe?.coreMemoryBytes,
      canvas: canvas && { width: canvas.width, height: canvas.height },
      devicePixelRatio: devicePixelRatio,
      visible: document.visibilityState,
      focused: document.hasFocus(),
      active: document.activeElement === canvas,
      camera: probe?.cameraPosition,
    };
  });
  assert(!ready.fatal, ready.fatal);
  assert.equal(ready.visible, "visible");
  assert.equal(ready.focused, true);
  assert.deepEqual(ready.canvas, { width, height }, "Canvasgröße stimmt nicht mit der angeforderten Auflösung überein");
  assert(Math.abs(ready.devicePixelRatio-1)<1e-6);
  assert.equal(ready.adapter?.device?.toLowerCase(), "0x744c");
  assert.match(ready.adapter?.description ?? "", /RX 7900 XTX/i);
  assert.equal(ready.adapter?.isFallbackAdapter, false);
  assert.equal(ready.adapter?.timestampQuery, true, "WebGPU-Zeitstempel fehlen");
  assert(ready.gpuBytes > 0, "Grafikspeicherbelegung der Lagunenszene fehlt");
  assert([1, 2, 3].includes(ready.quality?.effective));
  assert.deepEqual(ready.quality?.requested, qualityRequest);
  if (qualityRequest === "auto") {
    assert.equal(ready.quality.reason, "gpu-probe");
    assert.equal(ready.quality.probeGpuMs.length, 5);
  } else {
    assert.equal(ready.quality.effective, Number(qualityRequest));
    assert.equal(ready.quality.reason, "address");
  }

  const canvas = page.locator(".sprengplatz canvas");
  await canvas.focus();
  const start = await page.evaluate(() => ({
    at: performance.timeOrigin + performance.now(),
    frame: window.__engineV2.frames.at(-1)?.frame,
    camera: window.__engineV2.cameraPosition,
    focused: document.activeElement === document.querySelector(".sprengplatz canvas"),
  }));
  assert(start.focused, "Kameraleinwand hat keinen Fokus");
  const wallStart = Date.now();
  await page.keyboard.down("KeyS");
  try {
    await page.waitForTimeout(30_000);
  } finally {
    await page.keyboard.up("KeyS");
  }
  const wallEnd = Date.now();
  const end = await page.evaluate(() => ({
    at: performance.timeOrigin + performance.now(),
    frame: window.__engineV2.frames.at(-1)?.frame,
    camera: window.__engineV2.cameraPosition,
    visible: document.visibilityState,
    focused: document.hasFocus(),
  }));

  // GPU query promises resolve after submission; leave a short drain interval before reading them.
  await page.waitForTimeout(1_000);
  const capture = await page.evaluate(({ startAt, endAt, firstFrame }) => {
    const probe = window.__engineV2;
    const frames = probe.frames.filter(frame => frame.frame > firstFrame && frame.submittedAt >= startAt && frame.submittedAt <= endAt);
    const steps = probe.steps.filter(step => step.startedAt <= endAt && step.endedAt >= startAt);
    const canvas = document.querySelector(".sprengplatz canvas");
    const frameRows = frames.map(frame => [frame.frame, frame.step,
      Math.round((frame.submittedAt - startAt) * 1000) / 1000,
      frame.cpuWorkMs, frame.cpuIntervalMs, frame.gpu?.frameMs ?? null,
      frame.completedAt === undefined ? null : Math.round((frame.completedAt - startAt) * 1000) / 1000,frame.gpu]);
    const stepRows = steps.map(({ report, startedAt: began, endedAt, changes }) => [
      report.step, report.totalMs, report.generateMs, report.applyMs, report.connectivityMs,
      report.formationMs, report.rapierTransferMs, report.physicsMs, report.releaseMs,
      report.returnMs, report.workUnits, report.workBudgetUnits, report.movingBodies,
      report.activeBodies, changes.blocks,
    ]);
    return {
      fatal: probe.fatal,
      quality: probe.quality,
      adapter: probe.adapter,
      sceneGpuBytes: probe.lagoon?.gpuBytes,
      coreMemoryBytes: probe.coreMemoryBytes,
      canvas: canvas && { width: canvas.width, height: canvas.height },
      visible: document.visibilityState,
      focused: document.hasFocus(),
      frames: frameRows,
      steps: stepRows,
      frameCount: frames.length,
      stepsBefore: steps.length,
    };
  }, { startAt: start.at, endAt: end.at, firstFrame: start.frame });
  assert(!capture.fatal, capture.fatal);
  assert.equal(capture.visible, "visible");
  assert.equal(capture.focused, true);
  assert.deepEqual(capture.canvas, { width, height });
  assert(capture.frames.length > 100, `Zu wenige Bildproben: ${capture.frames.length}`);
  assert(capture.steps.length > 0, "Keine CPU-Schritte im Messfenster");

  const gpuValues = capture.frames.map(frame => frame[5]).filter(Number.isFinite).sort((a, b) => a - b);
  const stats = values => {
    if (!values.length) return { count: 0, mean: null, p95: null, max: null };
    return {
      count: values.length,
      mean: values.reduce((sum, value) => sum + value, 0) / values.length,
      p95: values[Math.ceil(values.length * 0.95) - 1],
      max: values.at(-1),
    };
  };
  const gpuBySecond = new Map();
  for (const [frame, , atMs, , , gpuMs] of capture.frames) {
    if (Number.isFinite(gpuMs)) {
      const second = Math.floor(atMs / 1000);
      const bucket = gpuBySecond.get(second) ?? [];
      bucket.push(gpuMs);
      gpuBySecond.set(second, bucket);
    }
  }
  const gpuSeconds = [...gpuBySecond].map(([second, times]) => ({ second, ...stats(times) }));
  const totalStepMs = capture.steps.map(row => row[1]).filter(Number.isFinite).sort((a, b) => a - b);
  const cpuFrameMs = capture.frames.map(row => row[3]).filter(Number.isFinite).sort((a, b) => a - b);
  const distance = Math.hypot(...end.camera.map((value, index) => value - start.camera[index]));
  const p95 = gpuValues.length ? gpuValues[Math.ceil(gpuValues.length * 0.95) - 1] : null;
  const max = gpuValues.at(-1) ?? null;
  const applicableLimit = ready.quality.effective === 3 && height === 1440 ? 8
    : ready.quality.effective === 3 && height === 2160 ? 12
      : ready.quality.effective === 1 && height === 1080 ? 4 : null;
  const acceptance = {
    displayAtLeast60Hz: screen.CurrentRefreshRate >= 60,
    resolution: capture.canvas.width === width && capture.canvas.height === height,
    realCameraMovement: distance > 1,
    durationAtLeast30Seconds: end.at - start.at >= 30_000,
    gpuSamples: gpuValues.length > 100,
    gpuLimitMs: applicableLimit,
    gpuP95WithinLimit: applicableLimit === null ? null : p95 <= applicableLimit,
    maximumWithin2P95: p95 !== null && max <= 2 * p95,
    selectedQuality: qualityRequest === "auto"
      ? ready.quality.reason === "gpu-probe" && ready.quality.probeGpuMs.length === 5
      : ready.quality.effective === Number(qualityRequest),
    noPageErrors: pageErrors.length === 0,
  };
  const result = {
    schema: "hestia-welt-fahrt-v1",
    run,
    requested: { weather, height, quality: qualityRequest, durationMs: 30_000 },
    url: page.url(),
    host: {
      ...host,
      os: `${os.platform()} ${os.release()}`,
      architecture: os.arch(),
      cpu: os.cpus()[0]?.model,
      logicalCores: os.cpus().length,
      totalMemoryBytes: os.totalmem(),
    },
    browser: { name: "Chrome", version: browser.version() },
    screen,
    wallDurationMs: wallEnd - wallStart,
    activeDurationMs: end.at - start.at,
    resolution: { requested: [width, height], canvas: capture.canvas, devicePixelRatio: 1 },
    quality: ready.quality,
    adapter: ready.adapter,
    memory: { sceneGpuBytes: capture.sceneGpuBytes, coreMemoryBytes: capture.coreMemoryBytes },
    camera: { input: "KeyS", before: start.camera, after: end.camera, distanceMeters: distance,
      firstFrame: start.frame, lastFrame: end.frame },
    gpu: { frameMs: stats(gpuValues), worstSecondMeanMs: Math.max(...gpuSeconds.map(item => item.mean)),
      seconds: gpuSeconds, framesWithoutTimestamp: capture.frames.length - gpuValues.length,
      samples: capture.frames.map(row => [row[0], row[1], row[2], row[5], row[6],row[7]]) },
    cpu: {
      frameWorkMs: stats(cpuFrameMs),
      stepTotalMs: stats(totalStepMs),
      stepFields: ["step", "totalMs", "generateMs", "applyMs", "connectivityMs", "formationMs",
        "rapierTransferMs", "physicsMs", "releaseMs", "returnMs", "workUnits", "workBudgetUnits",
        "movingBodies", "activeBodies", "changedBlocks"],
      steps: capture.steps,
    },
    pageErrors,
    acceptance,
    assumptions: [
      "HESTIA_WELT_HOST kommt aus welt-messen.ps1 und enthält Netzbetrieb, lokale Sitzung sowie Bildschirmauflösung und Bildfrequenz.",
      "Die Messung prüft die Renderauflösung bei devicePixelRatio 1. Die physische Ausgabe kann kleiner sein.",
      "KeyS bewegt die normale freie Kamera über die echte sichtbare Browser-Eingabe.",
      "GPU-Zeit stammt aus WebGPU timestamp-query; Szene-GPU-Speicher ist der von lagoonStats gemeldete Zähler.",
      "Die GZIP-Datei bleibt je Lauf unter 1.650.000 Byte, damit 18 Läufe unter 30 MB bleiben.",
    ],
  };
  const compressed = gzipSync(Buffer.from(JSON.stringify(result)), { level: 9 });
  assert(compressed.length <= 1_650_000, `Rohdatenbudget überschritten: ${compressed.length} Byte`);
  await writeFile(outputFile, compressed, { flag: "wx" });
  console.log(JSON.stringify({ outputFile, compressedBytes: compressed.length, gpu: result.gpu.frameMs,
    quality: result.quality, camera: result.camera, acceptance }));
  if(Object.values(acceptance).includes(false))console.error("FAIL",outputFile);
} finally {
  await page?.close();
  await browser?.close();
  await server.close();
}
