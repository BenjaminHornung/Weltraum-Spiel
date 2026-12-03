import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { createServer } from "vite";

const require = createRequire(import.meta.url);
const { PNG } = require(join(dirname(require.resolve("playwright-core/package.json")), "lib/utilsBundle.js"));
const app = fileURLToPath(new URL("../../", import.meta.url));
assert.ok(process.argv[2], "provide an output directory for the visibility evidence");
const output = resolve(process.argv[2]);
await mkdir(output, { recursive: true });

function deltaInCenter(a, b) {
  const first = PNG.sync.read(a);
  const second = PNG.sync.read(b);
  assert.equal(first.width, second.width);
  assert.equal(first.height, second.height);
  const centerX = Math.floor(first.width / 2), centerY = Math.floor(first.height / 2);
  let max = 0, changed = 0;
  for (let y = centerY - 4; y < centerY + 4; y++) {
    for (let x = centerX - 4; x < centerX + 4; x++) {
      const offset = (y * first.width + x) * 4;
      const delta = Math.max(...[0, 1, 2].map(channel =>
        Math.abs(first.data[offset + channel] - second.data[offset + channel])));
      max = Math.max(max, delta);
      changed += Number(delta >= 8);
    }
  }
  return { max, changed };
}

const server = await createServer({
  root: app, configFile: false, cacheDir: join(output, "vite-cache"),
  server: { host: "127.0.0.1", port: 0, hmr: false, ws: false },
});
let browser;
try {
  await server.listen();
  const address = server.httpServer.address();
  assert.ok(address && typeof address !== "string");
  const url = `http://127.0.0.1:${address.port}/hall-flight-occlusion`;
  const executablePath = process.env.WELTRAUM_PLAYWRIGHT_EXECUTABLE_PATH;
  browser = await chromium.launch({
    headless: false, ...(executablePath ? { executablePath } : { channel: "chrome" }),
  });
  const page = await browser.newPage({ viewport: { width: 240, height: 240 }, deviceScaleFactor: 1 });
  await page.route(url, route => route.fulfill({ contentType: "text/html",
    body: '<canvas style="position:fixed;inset:0;width:240px;height:240px"></canvas>' }));
  await page.goto(url);
  await page.evaluate(async () => {
    const [{ createRenderer }, { TerrainProjection }, { Vector3 }] = await Promise.all([
      import("/src/engine-v2/renderer.ts"), import("/src/engine-v2/terrain.ts"),
      import("/node_modules/three/build/three.module.js"),
    ]);
    const canvas = document.querySelector("canvas");
    const fail = message => { throw new Error(message); };
    const renderer = await createRenderer(canvas, false, fail, "high-performance", false, { drawFlightVoxels: true });
    const projection = new TerrainProjection();
    const view = { eye: new Vector3(1, 1, 1), forward: new Vector3(0, 0, 1),
      right: new Vector3(-1, 0, 0), up: new Vector3(0, 1, 0), tangent: 0.6 };
    const empty = {
      blockKeys: new Int32Array(), blockBits: new Uint8Array(), bodyIds: new Uint32Array(),
      bodyOrigins: new Int32Array(), bodyOffsets: new Uint32Array(), bodyCells: new Int32Array(),
      removedIds: new Uint32Array(), particlePositions: new Float32Array(),
      particleCellCounts: new Uint32Array(), particleMaterialIds: new Uint8Array(),
    };
    const blocker = new Uint8Array(512);
    const body = [];
    for (let y = 0; y < 8; y++) for (let x = 0; x < 8; x++) {
      const bit = (x + 4) + (y + 4) * 16;
      blocker[bit >> 3] |= 1 << (bit & 7);
      body.push(x, y, 0);
    }
    renderer.updateTerrain(projection);
    globalThis.hallOcclusion = {
      adapter: renderer.adapterInfo,
      obstacle(kind) {
        projection.apply({ ...empty, blockKeys: Int32Array.of(0, 0, 2),
          blockBits: kind === "fixed" ? blocker : new Uint8Array(512) });
        renderer.updateTerrain(projection);
        if (kind === "body") {
          renderer.updateBodies({ ...empty, bodyIds: Uint32Array.of(1), bodyOrigins: Int32Array.of(4, 4, 34),
            bodyOffsets: Uint32Array.of(0, body.length / 3), bodyCells: Int32Array.from(body) });
          renderer.updatePoses({ ids: Uint32Array.of(1), poses: Float32Array.of(0.5, 0.5, 4, 0, 0, 0, 1) });
        }
      },
      async draw(z) {
        renderer.updateFlightVoxels(z === null ? empty : { ...empty,
          particlePositions: Float32Array.of(1, 1, z), particleCellCounts: Uint32Array.of(64),
          particleMaterialIds: Uint8Array.of(8) });
        await renderer.render(view).done;
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      },
      dispose() { renderer.dispose(); },
    };
  });

  const images = page.locator("canvas");
  const summary = { adapter: await page.evaluate(() => globalThis.hallOcclusion.adapter), cases: {} };
  for (const obstacle of ["fixed", "body"]) {
    await page.evaluate(kind => globalThis.hallOcclusion.obstacle(kind), obstacle);
    const shot = async (label, z) => {
      await page.evaluate(depth => globalThis.hallOcclusion.draw(depth), z);
      return images.screenshot({ path: join(output, `${obstacle}-${label}.png`) });
    };
    const baseline = await shot("baseline", null);
    const hidden = await shot("behind", 5);
    const visible = await shot("front", 3);
    const cleared = await shot("cleared", null);
    const metrics = {
      hidden: deltaInCenter(baseline, hidden),
      visible: deltaInCenter(baseline, visible),
      cleared: deltaInCenter(baseline, cleared),
    };
    summary.cases[obstacle] = metrics;
    await writeFile(join(output, "occlusion.json"), JSON.stringify(summary, null, 2));
    assert.ok(metrics.hidden.max <= 2, `${obstacle}: the packet behind the obstacle is visible`);
    assert.ok(metrics.visible.changed >= 32, `${obstacle}: the front packet is missing`);
    assert.ok(metrics.cleared.max <= 2, `${obstacle}: the empty snapshot did not clear the packet`);
  }
  await page.evaluate(() => globalThis.hallOcclusion.dispose());
} finally {
  await browser?.close();
  await server.close();
}
