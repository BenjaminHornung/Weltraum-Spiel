import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { once } from "node:events";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import http from "node:http";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { createServer, preview } from "vite";

const app = fileURLToPath(new URL("../../", import.meta.url));
const target = path.resolve(app, "../../engine/hestia-core/target-e8-output");
const git = (...args) => execFileSync("git", args, { cwd: app, encoding: "utf8", maxBuffer: 8 * 2 ** 20 });
const out = path.resolve(process.argv[2]);
const mode = process.argv[3] ?? "all";
assert.ok(["all", "smoke", "bench", "parity", "uncapped", "stress", "stress-once", "stress-probe", "patch-perf"].includes(mode));
await mkdir(out, { recursive: true });
const shipped = path.join(app, "public/engine-v2");
const reference = mode === "parity" ? process.env.HESTIA_E8_REFERENCE_CORES : shipped;
assert.ok(reference && path.isAbsolute(reference), "Parity requires HESTIA_E8_REFERENCE_CORES with the original E8 serial binaries");
const candidate = {
  scalar: path.join(reference, "scalar"),
  simd: path.join(reference, "simd"),
  "rebuilt-scalar": path.join(mode === "parity" ? shipped : target, "scalar"),
  "rebuilt-simd": path.join(mode === "parity" ? shipped : target, "simd"),
  "threaded-scalar": path.join(app, "public/engine-v2/threaded-scalar"),
  "threaded-simd": path.join(app, "public/engine-v2/threaded-simd"),
  "stress-scalar": path.join(target, "../target-e8-stress/threaded-scalar"),
  "stress-simd": path.join(target, "../target-e8-stress/threaded-simd"),
};
if (process.env.HESTIA_MEASURE_GATE) await once(process.stdin, "data");
process.stdin.pause();
const chrome = await chromium.launch({
  executablePath: process.env.WELTRAUM_PLAYWRIGHT_EXECUTABLE_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  headless: false, chromiumSandbox: true, ignoreDefaultArgs: ["--enable-unsafe-swiftshader"],
  args: ["--enable-webgpu-developer-features", "--force-high-performance-gpu", "--window-size=1600,1000"],
});
const write = (name, data) => writeFile(path.join(out, name + ".json"), JSON.stringify(data) + "\n", { flag: "wx" });

async function productChecks() {
  const dev = await createServer({ root: app, configFile: path.join(app, "vite.config.ts"),
    server: { host: "127.0.0.1", port: 0, watch: null } });
  await dev.listen();
  const ctx = await chrome.newContext();
  try {
    const page = await ctx.newPage();
    const base = `http://127.0.0.1:${dev.httpServer.address().port}`;
    const evidence = [];
    async function check(name, query, expected, route) {
      if (route) await page.route(route.url, route.handle);
      try {
        const r = await page.goto(base + "/?engineV2=einsturz&measure=1&e8check=" + name + query);
        assert.equal(await r.headerValue("Document-Isolation-Policy"), "isolate-and-credentialless");
        await page.waitForFunction(() => window.__engineV2?.core || window.__engineV2?.fatal, null, { timeout: 20_000 });
        const entry = await page.evaluate(() => ({
          core: window.__engineV2.core, fatal: window.__engineV2.fatal, isolated: self.crossOriginIsolated,
        }));
        evidence.push({ name, ...entry });
        await write("product-" + name, entry);
        assert.equal(entry.fatal, undefined);
        assert.equal(entry.isolated, true);
        if (expected) for (const [k, v] of Object.entries(expected)) assert.equal(entry.core[k], v);
        console.log("product", name, JSON.stringify(entry.core));
      } finally {
        if (route) await page.unroute(route.url, route.handle);
      }
    }
    await check("serial", "&kernThreads=0", { threads: 0, reason: "address", simd: true });
    await check("threaded", "&kernThreads=4", { threads: 4, reason: "address", simd: true });
    await check("fallback", "&kernThreads=4", { threads: 0, reason: "pool-failed" },
      { url: "**/engine-v2/threaded-simd/hestia_core.js", handle: r => r.abort() });
    await check("auto", "", { reason: "calibrated" });
    await check("cached", "", { reason: "cached" });
    await check("new-wasm", "", { reason: "calibrated" }, {
      url: "**/engine-v2/threaded-simd/hestia_core_bg.wasm", handle: async r => {
        const res = await r.fetch();
        // Append a valid empty custom section with an empty name; its bytes change the identity.
        await r.fulfill({ response: res, body: Buffer.concat([await res.body(), Buffer.from([0, 1, 0])]) });
      },
    });
    return evidence;
  } finally {
    await ctx.close();
    await dev.close();
  }
}

async function previewCheck() {
  const server = await preview({ root: app, configFile: path.join(app, "vite.build.config.mjs"),
    preview: { host: "127.0.0.1", port: 0 } });
  const ctx = await chrome.newContext();
  try {
    const origin = `http://127.0.0.1:${server.httpServer.address().port}`;
    const response = await fetch(origin);
    const dip = response.headers.get("Document-Isolation-Policy");
    const wasm = await fetch(origin + "/engine-v2/threaded-simd/hestia_core_bg.wasm");
    assert.equal(dip, "isolate-and-credentialless");
    assert.match(wasm.headers.get("Content-Type"), /^application\/wasm/);
    assert.equal(wasm.ok, true);
    await Promise.all([response.text(), wasm.arrayBuffer()]);
    const page = await ctx.newPage();
    await page.goto(origin + "/?engineV2=einsturz&measure=1&kernThreads=6");
    await page.waitForFunction(() => window.__engineV2?.core || window.__engineV2?.fatal, null, { timeout: 20_000 });
    const entry = await page.evaluate(() => ({
      core: window.__engineV2.core, fatal: window.__engineV2.fatal, isolated: self.crossOriginIsolated,
    }));
    await write("preview", { dip, wasmType: wasm.headers.get("Content-Type"), ...entry });
    assert.equal(entry.fatal, undefined);
    assert.equal(entry.isolated, true);
    assert.equal(entry.core.threads, 6);
    console.log("preview threaded", JSON.stringify(entry.core));
    if (mode === "uncapped") {
      await page.addInitScript(() => {
        const post = Worker.prototype.postMessage;
        Worker.prototype.postMessage = function (message, ...options) {
          if (message?.type === "start" && message.terrain === "haufen" && message.haufenCount === 800) {
            message = { ...message, stateHashStep: 3600 };
          }
          return Reflect.apply(post, this, [message, ...options]);
        };
      });
      for (const threads of [0, 6]) {
        const begin = new Date().toISOString();
        await page.goto(origin + `/?engineV2=haufen&count=800&measure=1&kernThreads=${threads}`);
        await page.bringToFront();
        await page.waitForFunction(() => window.__engineV2?.fatal ||
          window.__engineV2?.steps.some(({ report }) => report.step === 3600 && report.stateHash), null, { timeout: 240_000 });
        const result = await page.evaluate(() => {
          const data = window.__engineV2;
          if (data.fatal) return { fatal: data.fatal };
          const reports = data.steps.slice(0, 3600).map(sample => sample.report);
          const end = reports.at(-1);
          return {
            visible: document.visibilityState === "visible", crossOriginIsolated: self.crossOriginIsolated,
            steps: reports.length, hash: end.stateHash, core: data.core, replay: end.replay,
            awakePeak: Math.max(...reports.map(report => Math.max(report.activeBodies, report.activeBodiesBeforePhysics))),
            residentPeak: Math.max(...reports.map(report => report.bodyCount)),
          };
        });
        await write(`product-haufen800-${threads}`, { ...result, begin, end: new Date().toISOString() });
        assert.equal(result.fatal, undefined);
        assert.equal(result.visible, true);
        assert.equal(result.crossOriginIsolated, true);
        assert.equal(result.steps, 3600);
        assert.equal(result.core.threads, threads);
        assert.equal(result.replay.workLimits.activeLimit, 800);
        console.log("product haufen800", threads, result.hash, "awake", result.awakePeak, "resident", result.residentPeak);
      }
    }
  } finally {
    await ctx.close();
    server.httpServer.closeAllConnections();
    await new Promise(resolve => server.httpServer.close(resolve));
  }
}

function existingReplays() {
  const canonical = Object.fromEntries(["scalar", "simd"].map(simd => [
    simd, git("show", `HEAD:docs/hestia/engine-v2/phase-3/3.2/kern/replay-material-delta-${simd}.ndjson`)
      .trim().split(/\r?\n/).map((line, index) => {
        const { replay } = JSON.parse(line);
        return { name: `3.2-${index + 1}-${replay.terrain}`, replay };
      }),
  ]));
  const paths = git("ls-tree", "-r", "--full-tree", "--name-only", "HEAD", "--", "docs/hestia/engine-v2")
    .trim().split(/\r?\n/).filter(file => file.endsWith("/replay.json"));
  const older = paths.map((file, i) => ({ name: `Archiv-${i + 1}`, path: file,
    replay: JSON.parse(git("show", "HEAD:" + file)) }));
  assert.equal(older.length, 26);
  return { canonical, older };
}

function pressure(name, endStep, commands) {
  return { name, replay: { seed: "17845293", terrainId: 2, haufenCount: 200, endStep, commands, probe: true } };
}
const spheres = pressure("hall-spheres", 1800, Array.from({ length: 120 }, (_, i) =>
  ({ step: 1 + 10 * i, kind: "sphere", cell: [28 + 9 * (i % 12), 37, 12 + 10 * Math.floor(i / 12)], radius: 5, impulse: 2 })));
const roof = pressure("hall-roof-cuts", 600, Array.from({ length: 600 }, (_, i) =>
  ({ step: 1 + i, kind: "cut", cell: [24 + 4 * (i % 28), 34 + 4 * (Math.floor(i / 28) % 2), 8 + 8 * Math.floor(i / 56)] })));

async function bench() {
  const worker = await readFile(new URL("threads-evidence.worker.mjs", import.meta.url));
  const server = http.createServer(async (req, res) => {
    const h = { "Document-Isolation-Policy": "isolate-and-credentialless", "Cache-Control": "no-store" };
    try {
      if (req.url === "/") { res.writeHead(200, { ...h, "Content-Type": "text/html" }).end("<title>Hestia E8 · Kernmessung</title><p>E8 Kernmessung</p>"); return; }
      if (req.url === "/worker.mjs") { res.writeHead(200, { ...h, "Content-Type": "text/javascript" }).end(worker); return; }
      const [, dir, relative] = /^\/wasm\/([a-z-]+)\/([a-z0-9._/-]+)$/i.exec(req.url) ?? [];
      if (!Object.hasOwn(candidate, dir) || relative.split("/").includes("..")) { res.writeHead(404, h).end(); return; }
      const bytes = await readFile(path.join(candidate[dir], relative));
      res.writeHead(200, { ...h, "Content-Type": relative.endsWith(".wasm") ? "application/wasm" : "text/javascript" }).end(bytes);
    } catch { res.writeHead(404, h).end(); }
  });
  await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  const ctx = await chrome.newContext();
  try {
    const page = await ctx.newPage();
    await page.goto(`http://127.0.0.1:${server.address().port}/`);
    await page.bringToFront();
    assert.equal(await page.evaluate(() => document.visibilityState === "visible" && self.crossOriginIsolated), true);
    const { canonical, older } = existingReplays();
    const meta = { chrome: chrome.version(), base: git("rev-parse", "HEAD").trim(), corpus: older.map(({ name, path }) => ({ name, path })) };
    await write("meta", meta);
    async function measure(name, build, threads, jobs) {
      if (mode === "stress") {
        const previous = await readFile(path.join(out, name + ".json"), "utf8")
          .then(JSON.parse, error => { if (error.code !== "ENOENT") throw error; });
        if (previous) {
          assert.equal(previous.build, build);
          assert.equal(previous.threads, threads);
          assert.equal(previous.cases.length, jobs.length);
          assert.ok(previous.cases.every((entry, i) => entry.name === jobs[i].name &&
            entry.stressLimit === jobs[i].stressLimit && entry.awakePeak > 256));
          return;
        }
      }
      const begin = new Date().toISOString();
      const bind = mode === "parity" && (build.startsWith("rebuilt-") || build.startsWith("threaded-"));
      const result = await page.evaluate(({ build, threads, jobs, bind }) => new Promise((resolve, reject) => {
        const worker = new Worker("/worker.mjs", { type: "module" });
        const timeout = setTimeout(() => { worker.terminate(); reject(new Error("E8 worker timeout")); }, 900_000);
        worker.onmessage = ({ data }) => { clearTimeout(timeout); worker.terminate(); resolve(data); };
        worker.onerror = event => { clearTimeout(timeout); worker.terminate(); reject(new Error(event.message)); };
        worker.postMessage({ build, threads, jobs, bind });
      }), { build, threads, jobs, bind });
      await write(name, { ...result, begin, end: new Date().toISOString() });
      assert.equal(result.error, undefined);
      assert.equal(result.crossOriginIsolated, true);
      console.log(name, result.cases.length, result.cases[0].hash, result.poolInitMs ?? 0);
    }
    if (mode === "patch-perf") {
      for (let i = 1; i <= 3; i++) {
        await measure(`patch-perf-${i}`, "threaded-simd", 6, [{ ...spheres, timing: true }]);
      }
      return;
    }
    if (mode.startsWith("stress")) {
      const tasks = [];
      for (const simd of ["scalar", "simd"]) {
        for (const limit of [480, 800]) {
          for (const count of mode === "stress-probe" ? [0] : [0, 2, 4, 6]) {
            const jobs = Array.from({ length: mode === "stress" ? 10 : 1 }, (_, i) =>
              ({ ...spheres, name: "hall-spheres-" + i, replay: { ...spheres.replay, probe: false }, stressLimit: limit }));
            tasks.push(() => measure(`stress-${simd}-${limit}-${count}`, count ? `stress-${simd}` : `rebuilt-${simd}`, count, jobs));
          }
        }
      }
      // Only the deterministic stress checks overlap. Timing runs remain sequential.
      for (let i = 0; i < tasks.length; i += 4) {
        await Promise.all(tasks.slice(i, i + 4).map(task => task()));
      }
      return;
    }
    const jobsToTime = mode === "parity" ? [] : mode === "uncapped" ? [spheres, roof] : [spheres, ...canonical.simd.slice(0, 3), roof];
    const scenarios = jobsToTime.map(job => ({ ...job, timing: true }));
    for (let repeat = 1; repeat <= 3; repeat++) {
      for (const scenario of scenarios) {
        for (const threads of mode === "uncapped" && repeat === 1 ? [0, 6, 2, 4] : [0, 6]) {
          await measure(`timing-${scenario.name}-${threads}-${repeat}`, threads ? "threaded-simd" : "simd", threads, [scenario]);
        }
      }
    }
    for (const simd of ["scalar", "simd"]) {
      const jobs = [...canonical[simd], ...older, spheres];
      await measure(`parity-${simd}-0`, simd, 0, jobs);
      await measure(`parity-${simd}-rebuilt`, "rebuilt-" + simd, 0, jobs);
      for (const threads of [1, 2, 4, 6]) await measure(`parity-${simd}-${threads}`, `threaded-${simd}`, threads, jobs);
    }
  } finally {
    await ctx.close();
    await new Promise(resolve => server.close(resolve));
  }
}

try {
  if (mode === "all" || mode === "smoke") await productChecks();
  if (["all", "smoke", "bench", "uncapped"].includes(mode)) await previewCheck();
  if (mode !== "smoke") await bench();
} finally {
  await chrome.close();
}
