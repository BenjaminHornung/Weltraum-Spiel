import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { Worker } from "node:worker_threads";
import { gunzipSync, gzipSync } from "node:zlib";
import { probeTrace, schuttProbeJobs } from "./schutt-probe-jobs.mjs";

const [outArg, revision] = process.argv.slice(2);
assert.ok(outArg && revision, "Usage: schutt-node-probes.mjs <Rohdatenordner> <versiegelter Build-Commit>");
const out = resolve(outArg);
const app = new URL("../../", import.meta.url);
const digest = bytes => createHash("sha256").update(bytes).digest("hex");
const git = (...args) => execFileSync("git", args, { cwd: app, maxBuffer: 64 * 1024 * 1024 });
const pin = git("rev-parse", revision).toString().trim();
const hashes = {};
for (const variant of ["scalar", "simd", "threaded-scalar", "threaded-simd"]) {
  const mod = `public/engine-v2/${variant}/`;
  for (const name of ["hestia_core_bg.wasm", "hestia_core.js"]) {
    const relative = mod + name;
    const actual = digest(await readFile(new URL(relative, app)));
    const expected = digest(git("show", `${pin}:apps/weltraum-browser/${relative}`));
    assert.equal(actual, expected, `sealed ${variant}/${name}`);
    hashes[relative] = actual;
  }
}
await mkdir(out, { recursive: true });

function measure(build, threads) {
  const worker = new Worker(new URL("./schutt-node-worker.mjs", import.meta.url), {
    workerData: { build, threads, jobs: schuttProbeJobs, moduleDirectory: new URL(`public/engine-v2/${build}/`, app).href },
  });
  return new Promise((ok, reject) => {
    const timeout = setTimeout(() => {
      void worker.terminate();
      reject(new Error(`Node Schutt timeout at ${build}/${threads}`));
    }, 900_000);
    let result;
    worker.on("message", row => { result = row; });
    worker.on("error", reject);
    worker.on("exit", code => {
      clearTimeout(timeout);
      if (code !== 0 || !result) reject(new Error(`Node worker failed at ${build}/${threads}: exit ${code}`));
      else ok(result);
    });
  });
}

const lanes = [];
for (const variant of ["scalar", "simd"]) {
  let serial;
  for (const threads of [0, 1, 2, 4, 6]) {
    const name = `${variant}-${threads}t`;
    const build = threads ? "threaded-" + variant : variant;
    const runs = [];
    for (const repeat of [1, 2]) {
      const file = join(out, `${name}-${repeat}.json.gz`);
      const prior = await readFile(file).catch(error => {
        if (error.code !== "ENOENT") throw error;
        return null;
      });
      const result = prior ? JSON.parse(gunzipSync(prior)) : await measure(build, threads);
      assert.equal(result.error, undefined);
      assert.equal(result.build, build);
      assert.equal(result.actualRayonWorkers, threads);
      assert.equal(result.wasmSha256, hashes[`public/engine-v2/${build}/hestia_core_bg.wasm`]);
      assert.deepEqual(result.cases.map(item => item.name), schuttProbeJobs.map(job => job.name));
      if (!prior) await writeFile(file, gzipSync(JSON.stringify(result)), { flag: "wx" });
      serial ??= probeTrace(result);
      runs.push({ repeat, equalToSerial: probeTrace(result) === serial,
        cases: result.cases.map(({ name, hash, probe }) => ({ name, hash, pass: probe.pass ?? null, settled: probe.settled ?? null })) });
      console.log(name, repeat, `${runs.at(-1).equalToSerial ? "same" : "different"} from serial`, result.cases.length,
        prior ? "(verified existing evidence)" : "");
    }
    lanes.push({ name, threads, build, runs });
  }
}
const pass = lanes.every(lane => lane.runs.every(run => run.equalToSerial));
await writeFile(join(out, "abgleich-node-proben.json"), JSON.stringify({
  pin, node: process.version, v8: process.versions.v8, hashes, caseCount: schuttProbeJobs.length, pass, lanes,
}) + "\n", { flag: "wx" });
assert.ok(pass, "Node Schutt probe trace differs");
