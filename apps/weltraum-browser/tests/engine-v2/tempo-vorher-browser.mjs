import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { gzipSync } from "node:zlib";
import { chromium } from "@playwright/test";

const { values } = parseArgs({
  options: {
    scene: { type: "string" },
    "out-dir": { type: "string" },
    "bilder-dir": { type: "string" },
    "display-probe": { type: "string" },
    port: { type: "string", default: "5199" },
    "max-steps": { type: "string" },
  },
});

const sceneId = values.scene;
assert(sceneId && ["F4", "hall-spheres", "hall-roof-cuts", "hall-roof"].includes(sceneId),
  "Usage: --scene=F4|hall-spheres|hall-roof-cuts|hall-roof --out-dir=<dir> --bilder-dir=<dir>");
const outDir = path.resolve(values["out-dir"] ?? ".");
const bilderDir = path.resolve(values["bilder-dir"] ?? ".");
const port = Number(values.port);
const appDir = path.resolve(fileURLToPath(new URL("../../", import.meta.url)));

const roofCuts = Array.from({ length: 600 }, (_, i) => ({
  step: 1 + i,
  kind: "cut",
  cell: [24 + 4 * (i % 28), 34 + 4 * (Math.floor(i / 28) % 2), 8 + 8 * Math.floor(i / 56)],
}));

const hallSpheresEdits = Array.from({ length: 120 }, (_, i) => ({
  step: 1 + 10 * i,
  kind: "sphere",
  cell: [28 + 9 * (i % 12), 37, 12 + 10 * Math.floor(i / 12)],
  radius: 5,
  impulse: 2,
}));

const SCENES = {
  F4: {
    route: "engineV2=stadtblock&stadtfall=F4&measure=1",
    city: true,
    edits: [{ step: 30, kind: "sphere", cell: [238, 40, 266], radius: 10, impulse: 2 }],
    maxSteps: Number(values["max-steps"] ?? 3600),
    stopOnQuietAfter: 1500,
    marks: [300, 600, 900, 1500],
  },
  "hall-spheres": {
    route: "engineV2=einsturz&bauwerk=halle&measure=1",
    city: false,
    edits: hallSpheresEdits,
    maxSteps: Number(values["max-steps"] ?? 2400),
    stopOnQuietAfter: 1500,
    marks: [300, 600, 900, 1500],
  },
  "hall-roof-cuts": {
    route: "engineV2=einsturz&bauwerk=halle&measure=1",
    city: false,
    edits: roofCuts,
    maxSteps: Number(values["max-steps"] ?? 3600),
    stopOnQuietAfter: 1500,
    marks: [300, 600, 900, 1500],
  },
  "hall-roof": {
    route: "engineV2=einsturz&bauwerk=halle&measure=1",
    city: false,
    edits: [{ step: 1, kind: "structure-blast" }],
    maxSteps: Number(values["max-steps"] ?? 1560),
    stopOnQuietAfter: 0,
    marks: [300, 600, 900, 1500],
  },
};

const cfg = SCENES[sceneId];
const quietFields = [
  "particleCells", "flightPackets", "looseActiveCells", "activeBodies", "bodyCount",
  "releaseQueueLength", "pendingImpactCells", "impactPending", "detachedWaitingCells",
  "generationPending", "connectivityPending", "fracturePlansPending", "editsWaiting", "editsInProgress",
];

await mkdir(outDir, { recursive: true });
await mkdir(bilderDir, { recursive: true });

async function startPreviewServer() {
  const proc = spawn(
    process.execPath,
    ["./node_modules/vite/bin/vite.js", "preview", "--config", "vite.build.config.mjs",
      "--configLoader", "native", "--host", "127.0.0.1", "--port", String(port), "--strictPort"],
    { cwd: appDir, stdio: ["ignore", "pipe", "pipe"] },
  );
  let stderr = "";
  proc.stderr.on("data", chunk => { stderr += chunk; });
  const deadline = Date.now() + 20_000;
  const baseUrl = `http://127.0.0.1:${port}`;
  while (Date.now() < deadline) {
    if (proc.exitCode !== null) {
      throw new Error(`Vite preview exited early (${proc.exitCode}): ${stderr}`);
    }
    try {
      const res = await fetch(baseUrl);
      if (res.ok) return { proc, baseUrl };
    } catch { /* retry */ }
    await new Promise(r => setTimeout(r, 150));
  }
  proc.kill();
  throw new Error(`Vite preview timeout: ${stderr}`);
}

const { proc: serverProc, baseUrl } = await startPreviewServer();
let browser;

try {
  const executablePath = process.env.WELTRAUM_PLAYWRIGHT_EXECUTABLE_PATH
    ?? "C:/Program Files/Google/Chrome/Application/chrome.exe";
  browser = await chromium.launch({
    executablePath,
    headless: false,
    chromiumSandbox: true,
    ignoreDefaultArgs: ["--enable-unsafe-swiftshader"],
    args: ["--enable-webgpu-developer-features", "--window-size=2000,1200", "--force-high-performance-gpu"],
  });

  const context = await browser.newContext({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", err => errors.push(String(err)));

  await page.addInitScript(({ city, edits, marks, maxSteps }) => {
    const captures = [];
    Reflect.set(window, "__tempoCaptures", captures);
    let nextMarkIdx = 0;

    const raf = window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame = callback => raf(time => {
      const previous = window.__engineV2?.frames.at(-1)?.frame;
      callback(time);
      const view = window.__engineV2;
      const latest = view?.frames.at(-1);
      if (!latest || latest.frame === previous || nextMarkIdx >= marks.length) return;
      if (latest.step < marks[nextMarkIdx]) return;
      const requestedMark = marks[nextMarkIdx++];
      const capture = { requestedMark, step: latest.step, frame: latest.frame, png: null, error: null };
      captures.push(capture);
      const layers = document.querySelectorAll(".sprengplatz canvas");
      if (!layers.length) { capture.error = "No canvas found"; return; }
      const gpu = layers[0];
      if (!gpu.width || !gpu.height) { capture.error = "Zero canvas size"; return; }
      const composed = new OffscreenCanvas(gpu.width, gpu.height);
      const ctx = composed.getContext("2d");
      if (!ctx) { capture.error = "No 2d context"; return; }
      try {
        for (const c of layers) {
          if (c.width && c.height) ctx.drawImage(c, 0, 0, gpu.width, gpu.height);
        }
        void composed.convertToBlob().then(blob => {
          const reader = new FileReader();
          reader.onload = () => { capture.png = String(reader.result).split(",")[1]; };
          reader.onerror = () => { capture.error = String(reader.error); };
          reader.readAsDataURL(blob);
        }).catch(err => { capture.error = String(err); });
      } catch (err) {
        capture.error = String(err);
      }
    });

    const post = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (message, ...options) {
      if (message?.type === "start" && message.measure && "wasmUrl" in message) {
        if (!city) {
          message = { ...message, scheduledEdits: edits, stateHashStep: maxSteps, manualSteps: false };
        } else {
          message = { ...message, stateHashStep: maxSteps, manualSteps: false };
        }
        Reflect.set(window, "__tempoCaptureReplay", () => post.call(this, { type: "capture-replay" }));
      }
      return Reflect.apply(post, this, [message, ...options]);
    };
  }, { city: cfg.city, edits: cfg.edits, marks: cfg.marks, maxSteps: cfg.maxSteps });

  const url = `${baseUrl}/?${cfg.route}`;
  const beginUtc = new Date().toISOString();
  await page.goto(url);
  await page.bringToFront();
  await page.waitForFunction(
    () => document.querySelector(".sprengplatz[data-state=ready], .sprengplatz[data-state=error]"),
    undefined,
    { timeout: 120_000 },
  );

  // Check Chrome PID & Display Hz
  let displayProbe = null;
  if (values["display-probe"]) {
    const cdp = await browser.newBrowserCDPSession();
    const { processInfo } = await cdp.send("SystemInfo.getProcessInfo");
    const browserProc = processInfo.find(p => p.type === "browser");
    const titleMarker = `Tempo0-${sceneId}-${Date.now()}`;
    await page.evaluate(t => { document.title = t; }, titleMarker);
    await page.waitForTimeout(50);
    if (browserProc) {
      const probeRes = spawnSync(
        "powershell.exe",
        ["-NoProfile", "-NonInteractive", "-File", path.resolve(values["display-probe"]),
          "-BrowserPid", String(browserProc.id), "-TitleMarker", titleMarker],
        { encoding: "utf8", windowsHide: true },
      );
      if (probeRes.status === 0 && probeRes.stdout.trim()) {
        displayProbe = JSON.parse(probeRes.stdout.trim());
      } else {
        displayProbe = { error: probeRes.stderr || probeRes.stdout };
      }
    }
  }

  const startInfo = await page.evaluate(() => ({
    adapter: window.__engineV2?.adapter,
    core: window.__engineV2?.core,
    fatal: window.__engineV2?.fatal,
    visible: document.visibilityState === "visible",
    focused: document.hasFocus(),
    crossOriginIsolated: self.crossOriginIsolated,
    hardwareConcurrency: navigator.hardwareConcurrency,
    canvasCount: document.querySelectorAll(".sprengplatz canvas").length,
  }));
  assert.equal(startInfo.fatal, undefined, `Fatal at start: ${startInfo.fatal}`);
  assert(startInfo.adapter && !startInfo.adapter.isFallbackAdapter, "Expected real GPU adapter");

  const variant = `${startInfo.core.threads ? "threaded-" : ""}${startInfo.core.simd ? "simd" : "scalar"}`;
  const wasmBytes = await readFile(path.join(appDir, "public", "engine-v2", variant, "hestia_core_bg.wasm"));
  const expectedWasmSha256 = createHash("sha256").update(wasmBytes).digest("hex");

  // Wait until maxSteps or 30 consecutive quiet steps after stopOnQuietAfter (and past last mark)
  const minQuietStep = Math.max(cfg.stopOnQuietAfter, Math.max(...cfg.marks) + 30);
  const stopResult = await page.waitForFunction(
    ({ maxSteps, stopOnQuietAfter, minQuietStep, quietFields }) => {
      const probe = window.__engineV2;
      if (!probe) return false;
      if (probe.fatal) throw new Error(probe.fatal);
      const len = probe.steps.length;
      if (len >= maxSteps) return { step: len, quiet: false };
      if (stopOnQuietAfter > 0 && len >= minQuietStep) {
        const win = probe.steps.slice(len - 30, len);
        if (win.every(({ report }) => report.looseHistoryPending !== true &&
          quietFields.every(f => report[f] === 0))) {
          return { step: len, quiet: true };
        }
      }
      return false;
    },
    { maxSteps: cfg.maxSteps, stopOnQuietAfter: cfg.stopOnQuietAfter, minQuietStep, quietFields },
    { timeout: 360_000, polling: 100 },
  ).then(h => h.jsonValue());

  let endStep = stopResult.step;
  if (endStep < cfg.maxSteps) {
    const reqAfter = await page.evaluate(() => {
      const s = window.__engineV2.steps.at(-1).report.step;
      window.__tempoCaptureReplay();
      return s;
    });
    endStep = await page.waitForFunction(
      after => window.__engineV2.steps.find(x => x.report.step > after && x.report.stateHash)?.report.step ?? false,
      reqAfter,
      { timeout: 20_000 },
    ).then(h => h.jsonValue());
  } else {
    await page.waitForFunction(
      s => window.__engineV2.steps.some(x => x.report.step >= s && x.report.stateHash),
      endStep,
      { timeout: 20_000 },
    ).catch(() => undefined);
  }

  // Ensure all PNG blobs finished encoding
  await page.waitForFunction(
    expectedCount => {
      const caps = window.__tempoCaptures || [];
      return caps.length >= expectedCount && caps.every(c => c.png || c.error);
    },
    cfg.marks.length,
    { timeout: 10_000 },
  ).catch(() => undefined);

  const finishedUtc = new Date().toISOString();

  // Read steps in chunks of 120
  const steps = [];
  for (let from = 0; from < endStep; from += 120) {
    const chunk = await page.evaluate(
      ({ from, to }) => window.__engineV2.steps.slice(from, to),
      { from, to: Math.min(from + 120, endStep) },
    );
    steps.push(...chunk);
  }
  const meta = await page.evaluate(endStep => ({
    frames: window.__engineV2.frames.filter(f => f.step <= endStep).map(({ frame, step, gpu, completedAt, submittedAt, cpuIntervalMs }) => ({
      frame, step, gpuMs: gpu?.frameMs ?? null, completedAt, submittedAt, cpuIntervalMs,
    })),
    timeScale: window.__engineV2.timeScale,
    captures: window.__tempoCaptures,
    fatal: window.__engineV2.fatal,
  }), endStep);

  const savedImages = [];
  for (const cap of meta.captures) {
    if (cap.png) {
      const fileName = `${sceneId}_step_${cap.requestedMark}_actual_${cap.step}.png`;
      await writeFile(path.join(bilderDir, fileName), Buffer.from(cap.png, "base64"));
      savedImages.push({ requestedMark: cap.requestedMark, actualStep: cap.step, frame: cap.frame, fileName });
    } else {
      savedImages.push({ requestedMark: cap.requestedMark, actualStep: cap.step, frame: cap.frame, error: cap.error });
    }
  }

  const rows = steps.map(s => s.report);
  const stepTotals = rows.map(r => r.totalMs);
  const ownMs = rows.map(r => r.totalMs - r.physicsMs);
  const sortedTotals = [...stepTotals].sort((a, b) => a - b);
  const sortedOwn = [...ownMs].sort((a, b) => a - b);
  const pct = (s, p) => s.length ? s[Math.min(s.length - 1, Math.ceil(s.length * p) - 1)] : null;
  let worstSecMean = null, worstSecAt = null, roll = 0;
  for (let i = 0; i < stepTotals.length; i++) {
    roll += stepTotals[i];
    if (i >= 60) roll -= stepTotals[i - 60];
    if (i >= 59 && (worstSecMean === null || roll / 60 > worstSecMean)) {
      worstSecMean = roll / 60;
      worstSecAt = i - 58;
    }
  }
  const frameIntervals = meta.frames.map(f => f.cpuIntervalMs).filter(v => v !== null && Number.isFinite(v)).sort((a, b) => a - b);
  const gpuTimes = meta.frames.map(f => f.gpuMs).filter(v => v !== null && Number.isFinite(v)).sort((a, b) => a - b);

  let totalWorkUnits = 0, discardedRet = 0, discardedDep = 0, wakeupsTotal = 0, emergencyTotal = 0;
  let maxSleepAge = 0, maxPacketWait = 0, over167 = 0;
  for (const r of rows) {
    totalWorkUnits += r.workUnits ?? 0;
    discardedRet += r.retirementDiscardedWorkUnits ?? 0;
    discardedDep += r.depositDiscardedWorkUnits ?? 0;
    wakeupsTotal += (r.looseSleepingBodiesWoken ?? 0);
    emergencyTotal += (r.emergencyDeposits ?? []).length;
    maxSleepAge = Math.max(maxSleepAge, r.maxSleepingBodyAgeSteps ?? 0);
    maxPacketWait = Math.max(maxPacketWait, r.oldestPacketWaitSteps ?? 0);
    if (r.totalMs > 16.7) over167++;
  }

  const last = rows.at(-1);
  const summary = {
    scene: sceneId,
    beginUtc,
    finishedUtc,
    chromeVersion: browser.version(),
    url,
    displayProbe,
    adapter: startInfo.adapter,
    core: startInfo.core,
    variant,
    expectedWasmSha256,
    canvasCount: startInfo.canvasCount,
    stepsCaptured: rows.length,
    quietReached: stopResult.quiet,
    quietStep: stopResult.quiet ? stopResult.step : null,
    timing: {
      totalSumMs: stepTotals.reduce((a, b) => a + b, 0),
      meanMs: stepTotals.reduce((a, b) => a + b, 0) / stepTotals.length,
      p95Ms: pct(sortedTotals, 0.95),
      maxMs: pct(sortedTotals, 1),
      worstSecondMeanMs: worstSecMean,
      worstSecondStartStep: worstSecAt,
      stepsOver16_7Ms: over167,
      ownP999Ms: pct(sortedOwn, 0.999),
      ownMaxMs: pct(sortedOwn, 1),
      frameSamples: frameIntervals.length,
      frameIntervalP50Ms: pct(frameIntervals, 0.5),
      frameIntervalP95Ms: pct(frameIntervals, 0.95),
      frameIntervalMaxMs: pct(frameIntervals, 1),
      gpuP50Ms: pct(gpuTimes, 0.5),
      gpuP95Ms: pct(gpuTimes, 0.95),
      gpuMaxMs: pct(gpuTimes, 1),
    },
    work: {
      totalWorkUnits,
      discardedRetirementUnits: discardedRet,
      discardedDepositUnits: discardedDep,
      discardedPct: totalWorkUnits > 0 ? ((discardedRet + discardedDep) / totalWorkUnits) * 100 : 0,
      maxWorkUnits: Math.max(...rows.map(r => r.workUnits ?? 0)),
      looseSleepingBodiesWoken: wakeupsTotal,
      emergencyDeposits: emergencyTotal,
    },
    waits: {
      maxSleepingBodyAgeSteps: maxSleepAge,
      maxPacketWaitSteps: maxPacketWait,
    },
    endState: {
      step: last.step,
      initialCells: last.initialCells,
      terrainCells: last.terrainCells,
      looseCells: last.looseCells,
      bodyCount: last.bodyCount,
      activeBodies: last.activeBodies,
      bodyCells: last.bodyCells,
      flightPackets: last.flightPackets,
      particleCells: last.particleCells,
      directRemovedCellsTotal: last.directRemovedCellsTotal,
      implicitLostCellsTotal: last.implicitLostCellsTotal,
      returnStats: last.returnStats,
      stateHash: last.stateHash ?? null,
    },
    images: savedImages,
    errors,
  };

  await writeFile(path.join(outDir, `${sceneId}.json`), JSON.stringify(summary, null, 2) + "\n");
  await writeFile(path.join(outDir, `${sceneId}.steps.json.gz`), gzipSync(JSON.stringify({ steps, frames: meta.frames })));
  console.log(JSON.stringify({
    scene: sceneId, variant, threads: startInfo.core.threads, reason: startInfo.core.reason,
    steps: rows.length, quiet: stopResult.quiet,
    worstSecMs: worstSecMean?.toFixed(2), maxMs: summary.timing.maxMs?.toFixed(2), over167,
    maxSleepAge, maxPacketWait, discardedPct: summary.work.discardedPct.toFixed(2),
    displayHz: displayProbe?.frequencyHz, monitor: displayProbe?.adapterDescription,
    images: savedImages.map(i => `${i.requestedMark}->${i.actualStep}`),
  }));
  assert.equal(errors.length, 0, `Page errors: ${errors.join("; ")}`);
} finally {
  if (browser) await browser.close().catch(() => {});
  serverProc.kill();
}
