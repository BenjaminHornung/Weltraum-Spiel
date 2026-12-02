// Run from apps/weltraum-browser with its installed dependencies.
import assert from "node:assert/strict";
import { readFile, readdir, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { createServer } from "node:http";
import path from "node:path";

const [file, preference = "high-performance"] = process.argv.slice(2);
assert(file && ["high-performance", "low-power"].includes(preference),
  "node auskunft.mjs ZIEL.json [high-performance|low-power]");
const require = createRequire(path.resolve("package.json"));
const { chromium } = require("playwright");
const packages = path.resolve("node_modules/@typescript");
const native = (await readdir(packages)).find(name => name.startsWith("typescript-" + process.platform + "-" + process.arch));
const declarations = await readFile(path.join(packages, native, "lib/lib.dom.d.ts"), "utf8");
const formats = [...declarations.match(/^type GPUTextureFormat = ([^;]+);/m)[1].matchAll(/"([^"]+)"/g)].map(hit => hit[1]);
assert(formats.includes("astc-12x12-unorm-srgb") && formats.includes("rgba16float"));
const server = createServer((_req, res) => res.end("<!doctype html><title>WebGPU-Adapterauskunft</title>"));
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
let browser;
try {
  browser = await chromium.launch({ channel: "chrome", headless: false, chromiumSandbox: true,
    args: ["--enable-webgpu-developer-features"], ignoreDefaultArgs: ["--enable-unsafe-swiftshader"] });
  const page = await browser.newPage();
  await page.goto("http://127.0.0.1:" + server.address().port);
  const result = await page.evaluate(async ({ formats, preference }) => {
    const adapter = await navigator.gpu.requestAdapter({ powerPreference: preference });
    if (!adapter || adapter.info.isFallbackAdapter) throw Error("Hardwareadapter fehlt");
    const features = [...adapter.features].sort();
    const requiredFeatures = features.filter(name => /^(texture-|depth32float-stencil8|bgra8unorm-storage|rg11b10ufloat-renderable|float32-(filterable|blendable))/.test(name));
    const device = await adapter.requestDevice({ requiredFeatures });
    const snapshot = object => Object.fromEntries(Object.getOwnPropertyNames(Object.getPrototypeOf(object))
      .filter(key => key !== "constructor" && typeof object[key] !== "function")
      .map(key => [key, Array.isArray(object[key]) ? object[key].map(snapshot) : object[key]]));
    try {
      const byFormat = {};
      for (const format of formats) {
        const block = format.match(/^astc-(\d+)x(\d+)/);
        const size = block ? [Number(block[1]), Number(block[2])] : [4, 4];
        const flags = {};
        for (const use of ["TEXTURE_BINDING", "RENDER_ATTACHMENT", "STORAGE_BINDING", "COPY_SRC", "COPY_DST"]) {
          device.pushErrorScope("validation");
          let reason;
          try {
            const texture = device.createTexture({ format, size, usage: GPUTextureUsage[use] });
            texture.createView();
            texture.destroy();
          } catch (error) { reason = String(error); }
          const validation = await device.popErrorScope();
          flags[use] = !(reason || validation);
        }
        byFormat[format] = flags;
      }
      return { adapter: snapshot(adapter.info), features, limits: snapshot(adapter.limits),
        enabledFeatures: [...device.features].sort(), deviceLimits: snapshot(device.limits),
        preferredCanvasFormat: navigator.gpu.getPreferredCanvasFormat(), powerPreference: preference,
        formatInventory: "GPUTextureFormat from the installed TypeScript DOM library; each createTexture/createView probed separately with the listed usage and format features enabled",
        formats: byFormat };
    } finally { device.destroy(); }
  }, { formats, preference });
  assert(result.formats.rgba16float.RENDER_ATTACHMENT && result.formats.rgba16float.TEXTURE_BINDING);
  assert(result.limits.maxTextureDimension2D > 0 && result.features.length > 0 && result.adapter.device);
  await writeFile(file, JSON.stringify({ browser: browser.version(), measuredAt: new Date().toISOString(), ...result }, null, 2) + "\n", { flag: "wx" });
  console.log(result.adapter.description, formats.length, "Formate", result.features.length, "Funktionen");
} finally {
  await browser?.close();
  server.close();
}
