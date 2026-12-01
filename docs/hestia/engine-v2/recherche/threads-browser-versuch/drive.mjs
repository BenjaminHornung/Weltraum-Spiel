// Full matrix. usage: node drive.mjs  -> results.json
import { createRequire } from "node:module";
import { statSync, writeFileSync, readFileSync } from "node:fs";
import { startServer } from "./server.mjs";
const { chromium } = createRequire(import.meta.url)("playwright");
const browser = await chromium.launch();
const results = { chromium: browser.version(), nodeBaseline: JSON.parse(readFileSync("res-serial-node.json", "utf8")), sizes: {}, runs: [] };
for (const b of ["serial", "par-nothreads", "threaded"]) results.sizes[b] = statSync(`out/${b}/hestia_core_bg.wasm`).size;
async function session(mode, port, jobs) {
  const srv = await startServer(port, mode);
  const page = await (await browser.newContext()).newPage();
  const logs = [];
  page.on("console", (m) => logs.push(m.text())); page.on("pageerror", (e) => logs.push("pageerror: " + e.message));
  await page.goto(`http://127.0.0.1:${port}/`);
  const info = await page.evaluate(() => window.pageInfo);
  for (const [build, n] of jobs) {
    const t = Date.now();
    const r = await page.evaluate(([b, n]) => window.runBarrage(b, n), [build, n]);
    const rec = { headers: mode, page: info, build, threads: n, wallSec: (Date.now() - t) / 1000, ...r, consoleLogs: logs.splice(0) };
    results.runs.push(rec);
    console.log(mode, build, n, rec.ok, rec.result?.hash ?? rec.error?.split("\n")[0], rec.result?.physics?.p95?.toFixed(1), rec.stage);
    writeFileSync("results.json", JSON.stringify(results, null, 1));
  }
  srv.close();
}
const only = process.argv[2];
if (!only || only === "A") await session("coopcoep", 8101, [["serial", 0], ["serial", 0], ["par-nothreads", 0], ["par-nothreads", 0],
  ["threaded", 1], ["threaded", 1], ["threaded", 2], ["threaded", 2], ["threaded", 4], ["threaded", 4]]);
if (!only || only === "B") await session("dip", 8102, [["threaded", 2], ["threaded", 4]]);
if (!only || only === "C") await session("none", 8103, [["serial", 0], ["par-nothreads", 0], ["threaded", 2]]);
await browser.close();
