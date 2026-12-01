// usage: node node-driver.mjs <dir-with-hestia_core.js> [runs]
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import path from "node:path";
import { runBarrage } from "./barrage.mjs";
const dir = path.resolve(process.argv[2]);
const runs = Number(process.argv[3] ?? 2);
const { default: init, World } = await import(pathToFileURL(path.join(dir, "hestia_core.js")));
const bytes = await readFile(path.join(dir, "hestia_core_bg.wasm"));
await init({ module_or_path: bytes });
const out = [];
for (let r = 0; r < runs; r++) out.push(runBarrage(World));
console.log(JSON.stringify(out, null, 1));
