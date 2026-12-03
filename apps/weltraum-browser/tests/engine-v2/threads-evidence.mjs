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
const prepareSchutt = mode === "prepare-schutt";
const schutt = mode === "hard-limits-schutt" || prepareSchutt;
const schuttD = mode === "schutt-d";
const followup = mode === "hard-limits-followup";
const hardLimits = mode === "hard-limits" || followup || schutt;
assert.ok(["all", "smoke", "bench", "parity", "hard-limits", "hard-limits-followup", "hard-limits-schutt", "prepare-schutt",
  "schutt-d", "uncapped", "stress", "stress-once", "stress-probe", "patch-perf"].includes(mode));
const shipped = path.join(app, "public/engine-v2");
const reference = mode === "parity" ? process.env.HESTIA_E8_REFERENCE_CORES : shipped;
assert.ok(reference && path.isAbsolute(reference), "Parity requires HESTIA_E8_REFERENCE_CORES with the original E8 serial binaries");
const candidate = {
  scalar: path.join(reference, "scalar"),
  simd: path.join(reference, "simd"),
  "rebuilt-scalar": path.join(mode === "parity" || hardLimits ? shipped : target, "scalar"),
  "rebuilt-simd": path.join(mode === "parity" || hardLimits ? shipped : target, "simd"),
  "threaded-scalar": path.join(app, "public/engine-v2/threaded-scalar"),
  "threaded-simd": path.join(app, "public/engine-v2/threaded-simd"),
  "stress-scalar": path.join(target, "../target-e8-stress/threaded-scalar"),
  "stress-simd": path.join(target, "../target-e8-stress/threaded-simd"),
};
let chrome;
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

const integrationEvidence = "docs/hestia/engine-v2/integration-2/rohdaten/";
const integrationBase = "a78e2053ccf6b9c4acc5b7eacf1d9f04b0f24ccf";
const integrationJson = file => JSON.parse(git("show", `${integrationBase}:${integrationEvidence}${file}`));
const sourceBase = schutt ? "c7a08a1c7ef44656f607e7792a62855f8289b341" : "8b33c0425e5b897a149d0d1e728c2450e40a3265";
const evidence = "docs/hestia/engine-v2/phase-4/harte-grenzen/rohdaten/";
const sourceEvidence = evidence + (schutt ? "nacharbeit/referenzen/g6/" : "referenzen/g5-abnahme/");
const sourceJson = file => JSON.parse(git("show", `${sourceBase}:${file}`));
const rubbleProbeJobs = [10_000, 80_000].map(cells => ({ name: `Schutt-Fall-${cells}`, rubbleProbeCells: cells }));
const schuttProbeJobs = [
  ...rubbleProbeJobs,
  ...["B", "E"].map(kind => ({ name: `Schutt-${kind}`, rubbleCase: kind })),
  ...["F", "G", "H1", "H2", "I"].map(kind => ({ name: `Schutt-${kind}`, rubbleWorldCase: kind })),
];

function existingReplays() {
  const canonical = Object.fromEntries(["scalar", "simd"].map(simd => [
    simd, git("show", `${integrationBase}:docs/hestia/engine-v2/phase-3/3.2/kern/replay-material-delta-${simd}.ndjson`)
      .trim().split(/\r?\n/).map((line, index) => {
        const { replay } = JSON.parse(line);
        return { name: `3.2-${index + 1}-${replay.terrain}`, replay };
      }),
  ]));
  const paths = git("ls-tree", "-r", "--full-tree", "--name-only", integrationBase, "--", "docs/hestia/engine-v2")
    .trim().split(/\r?\n/).filter(file => file.endsWith("/replay.json"));
  const older = paths.map((file, i) => ({ name: `Archiv-${i + 1}`, path: file,
    replay: JSON.parse(git("show", `${integrationBase}:${file}`)) }));
  assert.equal(older.length, 26);
  return { canonical, older };
}

function hallReplayJobs(simd) {
  return ["hall-spheres", "hall-roof-cuts", "hall-roof", "sphere-burst"].map(scene => {
    const path = evidence + `nacharbeit/endmessung-rx/${scene}/${simd ? "simd-6t" : "scalar-0t"}-1.json`;
    const { fixedReplay: replay } = sourceJson(path);
    assert.equal(replay.format, "hestia-replay/1");
    assert.equal(replay.simd, simd);
    return { name: `Schutt-${scene}`, path, replay, audit: true, schutt: true };
  });
}

async function hardLimitsMatrix(page, measure, canonical, older) {
  const comparisons = [];
  const probeComparisons = [];
  const divergences = [];
  const comparisonBase = followup || schutt ? sourceBase : integrationBase;
  const unchangedInputFields = ["format", "seed", "terrain", "terrainId", "haufenCount", "workLimits", "commands", "endStep"];
  for (const [variant, simd] of [["scalar", false], ["simd", true]]) {
    let serial;
    let serialProbe;
    for (const threads of [0, 1, 2, 4, 6]) {
      const lane = threads || "rebuilt";
      const name = `referenzen-${variant}-${threads}t`;
      const build = threads ? "threaded-" + variant : "rebuilt-" + variant;
      const old = integrationJson(`e8-matrix/parity-${variant}-${lane}.json`);
      const prior = followup || schutt ? sourceJson(sourceEvidence + name + "-1.json") : undefined;
      if (prior) assert.equal(prior.cases.length, 38, "baseline case count");
      const city = ["ruhe", "F1", "F2", "F3", "F4", "F5", "F6"].map(id =>
        integrationJson(`stadt/${id}/${variant}-${threads}t-1.json`));
      const jobs = [...canonical[variant], ...older, spheres, ...city.map(item => ({
        name: "Stadt-" + item.fall, replay: item.recording, fixedStep: item.pruefsumme.schritt,
      }))].map((job, index) => {
        const recorded = prior?.cases[index];
        if (recorded) {
          assert.equal(recorded.name, job.name);
          if (job.replay.format) {
            assert.equal(recorded.recording.wasmSha256, prior.wasmSha256);
            assert.equal(recorded.recording.stateHash, recorded.hash);
            for (const field of unchangedInputFields) {
              assert.deepEqual(recorded.recording[field], job.replay[field], `${job.name}: baseline ${field}`);
            }
          }
        }
        return { ...job, replay: recorded?.recording ?? job.replay, audit: true, schutt };
      });
      assert.equal(jobs.length, 38);
      assert.deepEqual(old.cases.map(item => item.name), jobs.slice(0, 31).map(item => item.name));
      const hallReplays = schutt ? hallReplayJobs(simd) : [];
      jobs.push(...hallReplays);
      const first = await measure(name + "-1", build, threads, jobs);
      assert.equal(first.cases.length, jobs.length);
      assert.equal(first.threads, threads);
      assert.equal(first.simd, simd);
      assert.notEqual(first.wasmSha256, prior?.wasmSha256 ?? old.wasmSha256, "The candidate must use the rebuilt WASM");
      serial ??= first.cases;
      const rebound = [];
      for (const [index, item] of first.cases.entries()) {
        const job = jobs[index];
        const previous = old.cases[index] ?? city[index - 31];
        const previousRun = prior?.cases[index];
        const priorHall = index >= 38 ? job.replay : undefined;
        assert.equal(item.name, job.name);
        assert.match(item.hash, /^[0-9a-f]{16}$/);
        if (job.fixedStep) assert.equal(item.balance.initialCells, previous.zellbilanz.anfang, `${item.name}: city cells`);
        if (item.hash !== serial[index].hash || item.fixedHash !== serial[index].fixedHash) {
          divergences.push({ name, case: item.name, serial: serial[index].hash, hash: item.hash,
            serialFixed: serial[index].fixedHash, fixedHash: item.fixedHash });
        }
        if (job.replay.format) {
          const { recording } = item;
          assert.equal(recording.wasmSha256, first.wasmSha256);
          assert.equal(recording.stateHash, item.hash);
          assert.equal(recording.simd, simd);
          assert.equal(recording.threads, threads);
          for (const field of unchangedInputFields) {
            assert.deepEqual(recording[field], job.replay[field], `${item.name}: ${field}`);
          }
          rebound.push({ name: item.name, recording });
        }
        const oldRecording = previousRun?.recording ?? previous?.recording ?? job.replay;
        comparisons.push({ variant, threads, name: item.name, terrain: job.replay.terrain ?? "halle", endStep: job.replay.endStep,
          oldHash: previousRun?.hash ?? priorHall?.stateHash ?? previous.hash ?? previous.pruefsummeEnde.hash, newHash: item.hash,
          oldFixed: prior ? job.fixedStep && { schritt: job.fixedStep, hash: previousRun.fixedHash } : previous.pruefsumme,
          newFixed: job.fixedStep && { schritt: job.fixedStep, hash: item.fixedHash },
          oldWasmSha256: priorHall?.wasmSha256 ?? prior?.wasmSha256 ?? oldRecording.wasmSha256 ?? old.wasmSha256,
          newWasmSha256: first.wasmSha256,
          oldSceneVersion: oldRecording.sceneVersion, newSceneVersion: item.recording?.sceneVersion,
          oldMaterialVersion: oldRecording.materialVersion, newMaterialVersion: item.recording?.materialVersion,
          input: job.path, archiveHash: job.replay.stateHash,
          source: priorHall ? job.path : prior ? sourceEvidence + name + "-1.json" :
            index < 31 ? `e8-matrix/parity-${variant}-${lane}.json` : `stadt/${previous.fall}/${variant}-${threads}t-1.json`,
        });
      }
      assert.equal(rebound.length, 37 + hallReplays.length);
      await write(name + "-aufzeichnungen", rebound);
      const played = [];
      for (const entry of rebound) {
        const second = await page.evaluate(({ build, recording }) => new Promise(resolve => {
          const worker = new Worker("/src/engine-v2/simulation.worker.ts", { type: "module" });
          const done = value => { clearTimeout(timeout); worker.terminate(); resolve(value); };
          const timeout = setTimeout(() => done({ error: "Product replay timeout" }), 240_000);
          worker.onerror = event => done({ error: event.message || "Product Worker failed" });
          worker.onmessage = ({ data }) => {
            if (data.type === "error") done({ error: data.message });
            else if (data.report?.replay) done({ recording: data.report.replay });
          };
          worker.postMessage({ type: "start", wasmUrl: new URL(`/wasm/${build}/hestia_core.js`, location.href).href,
            terrain: recording.terrain, haufenCount: recording.haufenCount, measure: false, replay: recording,
            core: { simd: recording.simd, requested: String(recording.threads), threads: recording.threads, reason: "address" } });
        }), { build, recording: entry.recording });
        if (second.error) {
          divergences.push({ name, case: entry.name, replayError: second.error });
        } else {
          assert.deepEqual(second.recording, entry.recording, `${name}, ${entry.name}: Product Worker playback`);
        }
        played.push({ name: entry.name, playedHash: second.recording?.stateHash, error: second.error });
      }
      // The E8 pressure case intentionally retains changes and follows its original probe path.
      const pressureResult = await measure(name + "-druckprobe-2", build, threads, [jobs[30]]);
      if (pressureResult.cases[0].hash !== first.cases[30].hash) {
        divergences.push({ name, case: jobs[30].name, first: first.cases[30].hash, second: pressureResult.cases[0].hash });
      }
      await write(name + "-wiedergabe-2", played);
      if (schutt) {
        const probeFirst = await measure(name + "-schutt-probe-1", build, threads, schuttProbeJobs);
        const probeSecond = await measure(name + "-schutt-probe-2", build, threads, schuttProbeJobs);
        assert.equal(probeFirst.wasmSha256, first.wasmSha256);
        assert.equal(probeSecond.wasmSha256, first.wasmSha256);
        const trace = run => JSON.stringify(run.cases.map(item => ({
          name: item.name,
          hash: item.hash,
          state: item.probe.steps ?? item.probe,
        })), (key, value) => (key === "ms" || key.endsWith("Ms")) ? undefined : value);
        serialProbe ??= trace(probeFirst);
        if (trace(probeFirst) !== serialProbe || trace(probeSecond) !== serialProbe) {
          divergences.push({ name, case: "Schutt-Probe", error: "Schutt probe trace differs" });
        }
        probeComparisons.push({ name, variant, threads, wasmSha256: probeFirst.wasmSha256,
          cases: probeFirst.cases.map(({ name, hash, probe }, index) => ({
            name, hash, secondHash: probeSecond.cases[index].hash,
            audit: probe.errors === undefined ? null
              : probe.errors.length === 0 && probeSecond.cases[index].probe.errors.length === 0,
            pass: probe.pass ?? null, settled: probe.settled ?? null, steps: probe.steps?.length ?? probe.maxSteps ?? null,
          })) });
      }
      console.log(name, "Product Worker verified", played.filter(item => !item.error).length, "/", played.length);
    }
  }
  await write("abgleich", { integrationBase, comparisonBase, casesPerLane: schutt ? 42 : 38,
    probeCasesPerLane: schutt ? schuttProbeJobs.length : 0, runsPerCase: 2, comparisons, probeComparisons, divergences });
  const rows = comparisons.filter(item => item.threads === 0).map(item =>
    `| ${item.variant} | ${item.name} | ${item.endStep} | \`${item.oldHash}\` | \`${item.newHash}\` |`);
  const table = [schutt ? "# J · Stand c7a08a1c und Schutt-Prüfsummen"
    : followup ? "# G6 · Stand 8b33c042 und neue Bezugsprüfsummen" : "# G5 · Integrationsstand und neue Bezugsprüfsummen", "",
    "Die Tabelle zeigt den seriellen Endhash. Der JSON-Abgleich enthält alle Threadzahlen, die festen Stadtprüfpunkte und etwaige Abweichungen.", "",
    `Die Wiedergabedateien enthalten ${schutt ? 41 : 37} Versuche über den Produkt-Worker pro Spur. Der E8-Kugellastfall wurde zweimal mit seinem ursprünglichen Testwerkzeug ausgeführt.`, "",
    schutt ? "| Bauart | Fall | Endschritt | c7a08a1c | Schutt |"
      : followup ? "| Bauart | Fall | Endschritt | 8b33c042 | Nacharbeit |" : "| Bauart | Fall | Endschritt | Zusammenführung 2 | Harte Grenzen |",
    "|---|---|---:|---|---|", ...rows, ""].join("\n");
  await writeFile(path.join(out, "abgleich.md"), table, { flag: "wx" });
  assert.deepEqual(divergences, [], "Repeatability and cross-thread agreement");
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
  const audit = await readFile(new URL("schutt-audit.mjs", import.meta.url));
  const route = async (req, res, next) => {
    const h = { "Document-Isolation-Policy": "isolate-and-credentialless", "Cache-Control": "no-store" };
    try {
      if (req.url === "/") { res.writeHead(200, { ...h, "Content-Type": "text/html" }).end("<title>Hestia E8 · Kernmessung</title><p>E8 Kernmessung</p>"); return; }
      if (req.url === "/worker.mjs") { res.writeHead(200, { ...h, "Content-Type": "text/javascript" }).end(worker); return; }
      if (req.url === "/schutt-audit.mjs") { res.writeHead(200, { ...h, "Content-Type": "text/javascript" }).end(audit); return; }
      if (hardLimits && req.url === "/city-block.bin") {
        res.writeHead(200, { ...h, "Content-Type": "application/octet-stream" })
          .end(await readFile(path.join(app, "src/engine-v2/city/city-block.bin")));
        return;
      }
      const [, dir, relative] = /^\/wasm\/([a-z-]+)\/([a-z0-9._/-]+)$/i.exec(req.url) ?? [];
      if (!dir && hardLimits) { next(); return; }
      if (!Object.hasOwn(candidate, dir) || relative.split("/").includes("..")) { res.writeHead(404, h).end(); return; }
      const bytes = await readFile(path.join(candidate[dir], relative));
      res.writeHead(200, { ...h, "Content-Type": relative.endsWith(".wasm") ? "application/wasm" : "text/javascript" }).end(bytes);
    } catch { res.writeHead(404, h).end(); }
  };
  const vite = hardLimits ? await createServer({ root: app, configFile: path.join(app, "vite.config.ts"),
    server: { host: "127.0.0.1", port: 0, watch: null, hmr: false },
    plugins: [{ name: "g5-reference-cores", configureServer(server) { server.middlewares.use(route); } }],
  }) : undefined;
  const server = vite?.httpServer ?? http.createServer(route);
  if (vite) await vite.listen();
  else await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  const ctx = await chrome.newContext();
  try {
    const page = await ctx.newPage();
    await page.goto(`http://127.0.0.1:${server.address().port}/`);
    await page.bringToFront();
    assert.equal(await page.evaluate(() => document.visibilityState === "visible" && self.crossOriginIsolated), true);
    const { canonical, older } = schuttD ? { older: [] } : existingReplays();
    const meta = { chrome: chrome.version(), base: git("rev-parse", "HEAD").trim(), corpusRevision: integrationBase,
      corpus: older.map(({ name, path }) => ({ name, path })) };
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
      const bind = (mode === "parity" || hardLimits) && (build.startsWith("rebuilt-") || build.startsWith("threaded-"));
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
      return result;
    }
    if (schuttD) {
      const result = await measure("schutt-d-simd-6t", "threaded-simd", 6, rubbleProbeJobs);
      assert.equal(result.simd, true);
      assert.equal(result.threads, 6);
      const runs = result.cases.map(({ name, hash, probe: { steps, ...probe } }) =>
        ({ name, hash, ...probe, last: steps.at(-1), maxUnits: Math.max(...steps.map(step => step.workUnits)) }));
      await write("schutt-d", { wasmSha256: result.wasmSha256, threads: result.threads, simd: result.simd, runs });
      assert.ok(runs.every(run => run.gateD), "D: see schutt-d.json and per-step data");
      return;
    }
    if (hardLimits) {
      await hardLimitsMatrix(page, measure, canonical, older);
      return;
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
    if (vite) await vite.close();
    else await new Promise(resolve => server.close(resolve));
  }
}

if (prepareSchutt) {
  const { canonical, older } = existingReplays();
  for (const [variant, simd] of [["scalar", false], ["simd", true]]) {
    assert.equal(canonical[variant].length + older.length + 1, 31);
    assert.equal(hallReplayJobs(simd).length, 4);
    for (const threads of [0, 1, 2, 4, 6]) {
      const prior = sourceJson(sourceEvidence + `referenzen-${variant}-${threads}t-1.json`);
      assert.equal(prior.cases.length, 38);
      assert.equal(prior.threads, threads);
      assert.equal(prior.simd, simd);
      assert.equal(prior.cases.filter(row => row.recording).length, 37);
      for (const scene of ["ruhe", "F1", "F2", "F3", "F4", "F5", "F6"]) {
        assert.ok(integrationJson(`stadt/${scene}/${variant}-${threads}t-1.json`).recording);
      }
    }
  }
  console.log(`Prepared: 31 prior cases, 7 city cases, 4 hall replays, ${schuttProbeJobs.length} Schutt WASM cases per lane; no browser started`);
  process.exit(0);
}
await mkdir(out, { recursive: true });
if (process.env.HESTIA_MEASURE_GATE) await once(process.stdin, "data");
process.stdin.pause();
chrome = await chromium.launch({
  executablePath: process.env.WELTRAUM_PLAYWRIGHT_EXECUTABLE_PATH ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
  headless: false, chromiumSandbox: true, ignoreDefaultArgs: ["--enable-unsafe-swiftshader"],
  args: ["--enable-webgpu-developer-features", "--force-high-performance-gpu", "--window-size=1600,1000"],
});
try {
  if (mode === "all" || mode === "smoke") await productChecks();
  if (["all", "smoke", "bench", "uncapped"].includes(mode)) await previewCheck();
  if (mode !== "smoke") await bench();
} finally {
  await chrome.close();
}
