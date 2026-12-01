import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { once } from "node:events";
import { createRequire } from "node:module";

const root = new URL("../../", import.meta.url);
const require = createRequire(new URL("apps/weltraum-browser/package.json", root));
const playwright = process.env.HESTIA_V2_PLAYWRIGHT ??
  "C:/IFI_SourceCode/Temp/Hestia/reference-660fa69f/apps/weltraum-browser/node_modules/playwright";
const { chromium } = require(playwright);
const [scene, variant, steps, phase, pileCase, target = "target", mode = "headless"] = process.argv.slice(2);
const headless = mode === "headless";
const browserExecutable = headless
  ? process.env.WELTRAUM_PLAYWRIGHT_EXECUTABLE_PATH
  : "C:/Program Files/Google/Chrome/Application/chrome.exe";
assert(/^target(?:-[\w-]+)?$/.test(target));
const web = `${target}/wasm32-unknown-unknown/release/web`;
const loadJson = url => JSON.parse(readFileSync(url, "utf8"));
function editFor(scene) {
  if (scene === 0) {
    const {supportPerBody} = loadJson(new URL("docs/hestia/engine-v2/lastklassen/S.json", root));
    return { kind: "box", min: supportPerBody.minOffset, size: supportPerBody.size };
  }
  if (scene === 1) {
    const { worldBlocks, solidMin, solidSize, ...excavation } = loadJson(new URL("scenes.json", import.meta.url)).m;
    return { kind: "excavation", ...excavation };
  }
  return null;
}
const routes = new Map([
  ["/", ["index.html", "text/html; charset=utf-8"]],
  ["/page.mjs", ["page.mjs", "text/javascript; charset=utf-8"]],
  ["/worker.mjs", ["worker.mjs", "text/javascript; charset=utf-8"]],
  ["/kern.js", [web + "/kern.js", "text/javascript; charset=utf-8"]],
  ["/kern_bg.wasm", [web + "/kern_bg.wasm", "application/wasm"]],
].map(([path, [file, type]]) => [path, { type, content: readFileSync(new URL(file, import.meta.url)) }]));

const server = createServer((request, response) => {
  const asset = routes.get(request.url);
  if (!asset) { response.writeHead(404).end(); return; }
  response.writeHead(200, {
    "Content-Type": asset.type,
    "Cross-Origin-Opener-Policy": "same-origin",
    "Cross-Origin-Embedder-Policy": "require-corp",
  }).end(asset.content);
});
server.listen(0, "127.0.0.1");
await once(server, "listening");

let browser;
try {
  browser = await chromium.launch({ headless, executablePath: browserExecutable });
  const page = await browser.newPage();
  await page.goto(`http://127.0.0.1:${server.address().port}/`);
  await page.waitForFunction(() => typeof window.runSimulation === "function");
  const result = await page.evaluate(options => window.runSimulation(options),
    { scene: Number(scene), variant: Number(variant), steps: Number(steps), pilot: phase === "A",
      pileCase: Number(pileCase), edit: editFor(Number(scene)) });
  assert.equal(result.worker, "DedicatedWorkerGlobalScope");
  assert.equal(result.crossOriginIsolated, true);
  console.log(JSON.stringify({
    ...result, chromium: browser.version(), headless, browserExecutable: browserExecutable ?? null,
    wasmSha256: createHash("sha256").update(routes.get("/kern_bg.wasm").content).digest("hex"),
  }));
} finally {
  await browser?.close();
  server.close();
}
