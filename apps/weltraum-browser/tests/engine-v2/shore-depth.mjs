import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "@playwright/test";
import { createServer } from "vite";

const [, , gpu, tag, display, outputRoot] = process.argv;
assert(display === undefined || display === "--ruhebild", "Option: --ruhebild");
const covered = display === "--ruhebild";
const adapters = { rtx: ["0x2db9", /RTX PRO 500/i], arc: ["0x7d51", /Arc.*Pro 140T/i], rx: ["0x744c", /RX 7900 XTX/i] };
assert(Object.hasOwn(adapters, gpu), "GPU angeben: rtx, arc oder rx.");
assert(/^[a-z0-9][a-z0-9-]{2,59}$/.test(tag ?? ""), "Neuen Laufnamen angeben.");
const output = new URL(`${outputRoot ?? "../../../../docs/hestia/engine-v2/phase-3/3.1/wasser"}/${tag}/`, import.meta.url);
await mkdir(new URL("../", output), { recursive: true });
await mkdir(output);
const width = 2560, height = 1440, seed = 17845293;
const poses = [
  { frame: 64, eye: [11.728, 10.792317528786173, 3.896], forward: [0.0820602654685925, -0.1125031521059046, 0.9902571148936319] },
  { frame: 65, eye: [11.754999999999999, 10.793669570437073, 3.91], forward: [0.08243594518207946, -0.11255708215669648, 0.9902197827746664] },
];
const regions = [
  { name: "Sandbank gegenüber", rect: [655, 760, 1110, 258] },
  { name: "Nahes Ufer", rect: [1300, 1020, 520, 320] },
];
const evidence = { tag, gpu, seed, resolution: [width, height], poses, waterTime: 12, regions, covered };
let server, browser;

try {
  const shader = await readFile(new URL("../../src/engine-v2/lagoonShaders.ts", import.meta.url));
  evidence.shaderSha256 = createHash("sha256").update(shader).digest("hex");
  const plants = await readFile(new URL("../../src/engine-v2/lagoon-plant-models.bin", import.meta.url));
  evidence.plantMeshSha256 = createHash("sha256").update(plants).digest("hex");
  server = await createServer({ root: fileURLToPath(new URL("../../", import.meta.url)), configFile: false,
    cacheDir: "node_modules/.vite-shore-depth", optimizeDeps: { noDiscovery: true, include: ["three"] },
    server: { host: "127.0.0.1", port: 0, strictPort: true, hmr: false }, plugins: [{
      name: "shore-depth-test", configureServer(vite) {
        vite.middlewares.use("/shore-depth", (_request, response) => {
          response.setHeader("Content-Type", "text/html; charset=utf-8");
          const cover = covered ? '<style>html{background:#17191b}body::after{content:"";position:fixed;inset:0;z-index:1;background:#17191b}</style>' : "";
          response.end(`<!doctype html><meta charset="utf-8"><title>Ufertest</title>${cover}<body style="margin:0"></body>`);
        });
      },
    }],
  });
  await server.listen();
  const { port } = server.httpServer.address();
  browser = await chromium.launch({ channel: "chrome", headless: false,
    args: ["--enable-webgpu-developer-features", "--force-device-scale-factor=1", "--start-maximized",
      ...(gpu === "arc" ? [] : ["--force-high-performance-gpu"]), ...(covered ? ["--force-dark-mode"] : [])],
  });
  evidence.browser = browser.version();

  async function capture(mask) {
    const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 1 });
    try {
      const page = await context.newPage();
      await page.bringToFront();
      await page.addInitScript(({ width, height, mask }) => {
        window.__shoreHooks = { frozenWrites: 0, maskModules: 0 };
        const write = GPUQueue.prototype.writeBuffer;
        GPUQueue.prototype.writeBuffer = function (target, offset, value, ...rest) {
          if (value instanceof Float32Array && value.length === 28 && value[16] === width && value[17] === height) {
            value = value.slice();
            value[3] = 12;
            window.__shoreHooks.frozenWrites++;
          }
          return write.call(this, target, offset, value, ...rest);
        };
        if (!mask) return;
        const create = GPUDevice.prototype.createShaderModule;
        GPUDevice.prototype.createShaderModule = function (descriptor) {
          if (descriptor.label !== "Lagune") return create.call(this, descriptor);
          const branch = /^\s*if\((floorPoint\.w>0\.[^\r\n]+)\)\{discard;\}$/m.exec(descriptor.code);
          if (!branch) throw Error("Sichtbarkeitstest des Wasserpasses fehlt.");
          const code = descriptor.code.replace(branch[0], `
            let blocked = ${branch[1]};
            let onPlane = floorPoint.w > 0. && abs(floorPoint.y-waterY) <= .0001;
            if (onPlane) { return vec4f(select(vec3f(1,0,0), vec3f(0,1,0), blocked), 1); }
            let oldBlocked = floorPoint.w > 0. && dot(floorPoint.xyz-frame.eye.xyz,ray) < t;
            if (blocked != oldBlocked) { return vec4f(1,0,1,1); }
            if (floorPoint.w > 0.) { return vec4f(select(vec3f(0,0,1), vec3f(1,1,0), blocked), 1); }
            return vec4f(0,0,0,1);`);
          window.__shoreHooks.maskModules++;
          return create.call(this, { ...descriptor, code });
        };
      }, { width, height, mask });
      await page.goto(`http://127.0.0.1:${port}/shore-depth`);
      const adapter = await page.evaluate(async ({ width, height, seed, gpu, covered }) => {
        const { createRenderer } = await import("/src/engine-v2/renderer.ts");
        const { initialView } = await import("/src/engine-v2/camera.ts");
        const { TerrainProjection } = await import("/src/engine-v2/terrain.ts");
        const canvas = document.createElement("canvas");
        canvas.style.cssText = `display:block;width:${width}px;height:${height}px`;
        document.body.append(canvas);
        let fatal;
        const renderer = await createRenderer(canvas, true, message => { fatal = message; },
          gpu === "arc" ? undefined : "high-performance", false, { queueLimit: 1 }, seed);
        const worker = new Worker("/src/engine-v2/simulation.worker.ts", { type: "module" });
        const projection = new TerrainProjection();
        try {
          const changes = await new Promise((resolve, reject) => {
            const timer = setTimeout(() => reject(Error("Lagunen-Kern startet nicht.")), 45000);
            worker.onerror = event => { clearTimeout(timer); reject(Error(event.message)); };
            worker.onmessage = ({ data }) => {
              if (data.type === "error") { clearTimeout(timer); reject(Error(data.message)); }
              if (data.type === "ready") { clearTimeout(timer); resolve(data.changes); }
            };
            worker.postMessage({ type: "start", terrain: "lagune", seed, haufenCount: 200, measure: false,
              wasmUrl: new URL("/engine-v2/simd/hestia_core.js", location.href).href });
          });
          projection.apply(changes);
          renderer.updateTerrain(projection);
        } finally { worker.terminate(); }
        async function draw(view, capture = true) {
          const frame = renderer.render(view);
          // Read the submitted canvas in the same task, before Chrome recycles its presentation texture.
          const png = covered && capture ? canvas.toDataURL("image/png").split(",")[1] : undefined;
          await Promise.all([frame.done, frame.gpu]);
          if (fatal) throw Error(fatal);
          if (canvas.width !== width || canvas.height !== height) throw Error("G-Puffer hat die falsche Auflösung.");
          return png;
        }
        window.__shoreDraw = async pose => {
          const view = initialView("lagune");
          view.eye.fromArray(pose.eye);
          view.forward.fromArray(pose.forward);
          view.right.crossVectors(view.forward, view.up.set(0, 1, 0)).normalize();
          view.up.crossVectors(view.right, view.forward);
          return draw(view);
        };
        window.__shoreStartView = async () => {
          const view = initialView("lagune");
          await draw(view, false);
          return draw(view);
        };
        window.__shoreLagoonStats = renderer.lagoonStats;
        return renderer.adapterInfo;
      }, { width, height, seed, gpu, covered });
      evidence.adapter = adapter;
      const [id, description] = adapters[gpu];
      assert.equal(adapter.isFallbackAdapter, false);
      assert.equal(adapter.device.toLowerCase(), id, JSON.stringify(adapter));
      assert.match(adapter.description, description);
      const pictures = [];
      for (const pose of poses) {
        const png = await page.evaluate(value => window.__shoreDraw(value), pose);
        pictures.push(covered ? png : (await page.locator("canvas").screenshot()).toString("base64"));
      }
      if (!mask) {
        const png = await page.evaluate(() => window.__shoreStartView());
        await page.waitForFunction(() => window.__shoreLagoonStats().plantVisibility?.complete, null, { timeout: 30_000 });
        evidence.lagoon = await page.evaluate(() => window.__shoreLagoonStats());
        const file = new URL("lagune.png", output);
        if (covered) await writeFile(file, Buffer.from(png, "base64"));
        else await page.locator("canvas").screenshot({ path: fileURLToPath(file) });
      }
      const hooks = await page.evaluate(() => window.__shoreHooks);
      assert.equal(hooks.frozenWrites, poses.length + (mask ? 0 : 2));
      assert.equal(hooks.maskModules, Number(mask));
      return await page.evaluate(async ({ pictures, regions, mask }) => {
        const images = await Promise.all(pictures.map(async picture => {
          const image = new Image();
          image.src = `data:image/png;base64,${picture}`;
          await image.decode();
          return image;
        }));
        const columns = Math.max(...regions.map(({ rect }) => rect[2]));
        const montage = document.createElement("canvas");
        montage.width = 2 * columns;
        montage.height = regions.reduce((sum, { rect }) => sum + rect[3], 0);
        const draw = montage.getContext("2d");
        let top = 0;
        const counts = regions.map(({ name, rect: [x, y, width, height] }) => {
          const pixels = new OffscreenCanvas(width, height).getContext("2d", { willReadFrequently: true });
          const frames = images.map((image, index) => {
            draw.drawImage(image, x, y, width, height, index * columns, top, width, height);
            if (!mask) return;
            pixels.drawImage(image, x, y, width, height, 0, 0, width, height);
            return pixels.getImageData(0, 0, width, height).data;
          });
          top += height;
          if (!mask) return;
          const result = { name, coplanarBoth: 0, switches: 0, waterOverSand: [0, 0], submerged: [0, 0],
            opaque: [0, 0], otherVisibilityChanges: [0, 0] };
          for (let offset = 0; offset < frames[0].length; offset += 4) {
            const colors = frames.map(frame => frame[offset] * 65536 + frame[offset + 1] * 256 + frame[offset + 2]);
            for (const [i, color] of colors.entries()) {
              if (color === 0xff0000) result.waterOverSand[i]++;
              if (color === 0x0000ff) result.submerged[i]++;
              if (color === 0xffff00) result.opaque[i]++;
              if (color === 0xff00ff) result.otherVisibilityChanges[i]++;
            }
            if (colors.every(color => color === 0xff0000 || color === 0x00ff00)) {
              result.coplanarBoth++;
              if (colors[0] !== colors[1]) result.switches++;
            }
          }
          return result;
        });
        return { counts, png: montage.toDataURL().split(",")[1] };
      }, { pictures, regions, mask });
    } finally { await context.close(); }
  }

  const mask = await capture(true);
  evidence.checks = mask.counts;
  await writeFile(new URL("sichtbarkeit.png", output), Buffer.from(mask.png, "base64"));
  const color = await capture(false);
  await writeFile(new URL("farbbild.png", output), Buffer.from(color.png, "base64"));
  for (const region of evidence.checks) {
    assert(region.coplanarBoth >= 1000, `${region.name}: zu wenige Sandpixel auf Wasserhöhe.`);
    assert(region.submerged.every(count => count > 0) && region.opaque.every(count => count > 0), region.name);
    assert.deepEqual(region.otherVisibilityChanges, [0, 0], `${region.name}: geänderte Sichtbarkeit abseits der Wasserhöhe.`);
    assert.equal(region.switches, 0, `${region.name}: ${region.switches} Wasser/Sand-Wechsel.`);
    assert.deepEqual(region.waterOverSand, [0, 0], `${region.name}: Wasser liegt auf Sand gleicher Höhe.`);
  }
  evidence.status = "PASS";
  console.log(JSON.stringify(evidence.checks));
} catch (error) {
  evidence.status = "FAIL";
  evidence.error = String(error);
  console.error(evidence.error);
  process.exitCode = 1;
} finally {
  await browser?.close();
  await server?.close();
  await writeFile(new URL("ufer.json", output), JSON.stringify(evidence, null, 2));
}
