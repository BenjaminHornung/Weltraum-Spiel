// Verlauf bis zur Ruhe: Viadukt F4 (Stadt) oder Kugelfall (Halle). Bestaende, wache Koerper, Pakete, Schrittzeit.
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const [wasmDir, scene, stepsArg, cityBin] = process.argv.slice(2);
const dir = pathToFileURL(wasmDir.endsWith("/") ? wasmDir : wasmDir + "/");
const { default: init, World } = await import(new URL("hestia_core.js", dir));
await init({ module_or_path: await readFile(new URL("hestia_core_bg.wasm", dir)) });
const world = scene === "f4" ? World.voxel_scene(17845293n, await readFile(cityBin)) : new World(17845293n, 2, undefined);
world.take_changes().free?.();
const STEPS = Number(stepsArg ?? 3000);
const edits = scene === "f4" ? [] : Array.from({ length: 120 }, (_, i) => ({ step: 1 + 10 * i, cell: [28 + 9 * (i % 12), 37, 12 + 10 * Math.floor(i / 12)] }));
let next = 0; const times = []; let keysPrinted = false, firstAllHard = null, lastNotHard = 0, over167 = 0, over333 = 0, maxAwake = 0, startFest = null;
const lines = [];
for (let step = 1; step <= STEPS; step++) {
  if (scene === "f4" && step === 30) world.submit_sphere(238, 40, 266, 10, 2.0);
  while (edits[next]?.step === step) { const [x, y, z] = edits[next].cell; world.submit_sphere(x, y, z, 5, 2); next++; }
  const t = performance.now(); const raw = world.step(); const dt = performance.now() - t; times.push(dt);
  if (dt > 16.7) over167++; if (dt > 33.3) over333++;
  const rep = JSON.parse(raw); world.take_changes().free?.();
  if (!keysPrinted) { keysPrinted = true; startFest = rep.terrainCells; console.log("Felder mit Ruhe/Schlaf/Warten:", Object.keys(rep).filter(k => /rest|sleep|wait|retire|return|discard|quiet|settle|awake|pending/i.test(k)).join(" ")); }
  const snap = world.bodies(); const sl = snap.sleeping(); let awake = 0; for (let i = 0; i < sl.length; i++) if (!sl[i]) awake++; const nb = sl.length; snap.free?.();
  if (awake > maxAwake) maxAwake = awake;
  const hard = nb === 0 && rep.flightPackets === 0;
  if (!hard) { lastNotHard = step; firstAllHard = null; } else if (firstAllHard === null && step > 60) firstAllHard = step;
  if (step % 300 === 0 || step === STEPS) lines.push(`Schritt ${step}: fest ${rep.terrainCells} lose ${rep.looseCells} Koerper ${nb} (wach ${awake}) Koerperzellen ${rep.bodyCells} Pakete ${rep.flightPackets} verloren ${rep.implicitLostCellsTotal}`);
}
for (const l of lines) console.log(l);
const s = [...times].sort((a, b) => a - b), mean = times.reduce((a, b) => a + b, 0) / times.length;
console.log(`Letzter Schritt mit Koerpern oder Flugpaketen: ${lastNotHard}; danach alles fest oder lose ab Schritt ${firstAllHard ?? "nicht erreicht"}; hoechstens ${maxAwake} wache Koerper`);
let worst = 0, worstAt = 0, run = 0; for (let i = 0; i < times.length; i++) { run += times[i]; if (i >= 60) run -= times[i - 60]; if (i >= 59 && run / 60 > worst) { worst = run / 60; worstAt = i - 58; } }
const longestAt = times.indexOf(s[s.length - 1]) + 1, total = times.reduce((a, b) => a + b, 0);
console.log(`Summe aller Schrittzeiten ${(total / 1000).toFixed(2)} s; schlechteste Sekunde (60 Schritte ab Schritt ${worstAt}) im Mittel ${worst.toFixed(2)} ms je Schritt; laengster Schritt ${s[s.length - 1].toFixed(2)} ms in Schritt ${longestAt}`);
console.log(`Schrittzeit in Node: Mittel ${mean.toFixed(2)} ms, Median ${s[s.length >> 1].toFixed(2)}, 95 % ${s[Math.floor(s.length * 0.95)].toFixed(2)}, 99 % ${s[Math.floor(s.length * 0.99)].toFixed(2)}, Maximum ${s[s.length - 1].toFixed(2)}; Schritte ueber 16,7 ms: ${over167}, ueber 33,3 ms: ${over333} von ${STEPS}`);
