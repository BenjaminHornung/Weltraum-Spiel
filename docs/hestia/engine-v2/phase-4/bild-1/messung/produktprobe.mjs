// From apps/weltraum-browser, with the RX free of timing runs.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { writeFile } from "node:fs/promises";
import path from "node:path";
import { pathToFileURL } from "node:url";
const require = createRequire(path.resolve("package.json"));
const { chromium } = require("playwright");
const { createServer } = await import(pathToFileURL(require.resolve("vite")));
const server = await createServer({ server: { host: "127.0.0.1", port: 0, hmr: false, watch: null } });
await server.listen();
let browser;
try {
  browser = await chromium.launch({ channel: "chrome", headless: false, chromiumSandbox: true,
    args: ["--enable-webgpu-developer-features", "--force-high-performance-gpu"] });
  const page = await browser.newPage({ viewport: { width: 640, height: 360 } });
  const url = "http://127.0.0.1:" + server.httpServer.address().port;
  const errors = [];
  page.on("pageerror", e => errors.push(String(e)));
  await page.goto(url + "/?engineV2=lagune&measure=1&fps=15&qualitaet=2&kamera=referenz&pruefbild=1&kernThreads=0");
  await page.waitForFunction(() => window.__engineV2?.fatal ||
    (window.__engineV2?.frames.at(-1)?.frame >= 6 && window.__engineV2?.repeatedPresents?.some(p => p.completedAt)), undefined, {timeout: 90000});
  const route = await page.evaluate(() => {
    const m = window.__engineV2;
    return { camera: m.cameraPosition, quality: m.quality?.effective, adapter: m.adapter,
      completedRepeats: m.repeatedPresents?.filter(p => p.completedAt).length, fatal: m.fatal ?? null };
  });
  assert.equal(route.fatal,null); assert.deepEqual(route.camera,[30,36,8]); assert.equal(route.quality,2);
  assert(route.completedRepeats > 0 && route.adapter.device === "0x744c");
  await page.goto(url + "/src/engine-v2/renderer.ts");
  const materials = await page.evaluate(async () => (await import("/tests/engine-v2/returned-material-gpu.mjs")).returnedMaterialProbe());
  const particle = await page.evaluate(async () => {
    const { createRenderer } = await import("/src/engine-v2/renderer.ts");
    const { initialView } = await import("/src/engine-v2/camera.ts");
    const { TerrainProjection } = await import("/src/engine-v2/terrain.ts");
    const canvas = document.createElement("canvas");
    Object.assign(canvas.style, { width:"64px", height:"64px" });
    document.body.replaceChildren(canvas);
    let fatal;
    const renderer = await createRenderer(canvas, false, m => { fatal=m; }, "high-performance", true);
    try {
      renderer.updateTerrain(new TerrainProjection());
      const view = initialView();
      const target = new OffscreenCanvas(1,1).getContext("2d",{willReadFrequently:true});
      async function center(step) {
        const frame = step === null ? renderer.repeatPresent() : renderer.render(view,{particleStep:step});
        target.drawImage(canvas,32,32,1,1,0,0,1,1);
        const result = Array.from(target.getImageData(0,0,1,1).data).slice(0,3);
        await frame.done;
        if (fatal) throw Error(fatal);
        return result;
      }
      const background = await center(0);
      renderer.addParticles({particlePositions: Float32Array.from(view.eye.clone().addScaledVector(view.forward,2).toArray()),
        particleVelocities:new Float32Array(3), particleCellCounts:Uint32Array.of(8000)},0);
      const opaque = await center(0), cached = await center(null), half = await center(18), expired = await center(36);
      return {background,opaque,cached,half,expired};
    } finally { renderer.dispose(); }
  });
  const decode = x => x<=.04045 ? x/12.92 : ((x+.055)/1.055)**2.4;
  const tone = l => {
    const x=l*2**(-.5), y=Math.min(1,x*(2.51*x+.03)/(x*(2.43*x+.59)+.14));
    return Math.round(255*(y <= .0031308 ? 12.92*y : 1.055*y**(1/2.4)-.055));
  };
  const dust = [183,132,85].map(b=>decode(b/255));
  const sky = [.66,.73,.77].map((bottom,c)=>decode(bottom)*(32.5/64)+decode([.24,.40,.54][c])*(1-32.5/64));
  const withinOne = (actual,expected) => actual.every((v,c)=>Math.abs(v-expected[c])<=1);
  assert(withinOne(particle.background,sky.map(tone)));
  assert(withinOne(particle.opaque,dust.map(tone)));
  assert.deepEqual(particle.cached,particle.opaque);
  assert(withinOne(particle.half,dust.map((l,c)=>tone((l+sky[c])/2))));
  assert.deepEqual(particle.expired,particle.background);
  assert.deepEqual(errors,[]);
  await writeFile(new URL("produktprobe.json",import.meta.url), JSON.stringify({route,materials,particle,errors},null,2)+"\n");
  console.log("PASS", JSON.stringify({route,materials,particle}));
} finally {
  await browser?.close();
  await server.close();
}
