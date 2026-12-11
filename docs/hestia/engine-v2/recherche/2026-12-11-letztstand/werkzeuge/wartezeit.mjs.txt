// Wartezeit bis fest: Wie viele Schritte vergehen je Koerper zwischen seinem letzten bewegten Schritt und der Rueckfuehrung ins Gelaende?
// "Bewegt" heisst: Lage aendert sich von Schritt zu Schritt um mehr als 0,05 m/s oder 0,1 rad/s (die Ruheschwellen des Kerns), gemessen an der Lage, nicht an der gemeldeten Geschwindigkeit.
// Aufruf: node wartezeit.mjs <wasmDir> f4|halle <schritte> <city-block.bin>
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const [wasmDir, scene, stepsArg, cityBin] = process.argv.slice(2);
const dir = pathToFileURL(wasmDir.endsWith("/") ? wasmDir : wasmDir + "/");
const { default: init, World } = await import(new URL("hestia_core.js", dir));
await init({ module_or_path: await readFile(new URL("hestia_core_bg.wasm", dir)) });
const world = scene === "f4" ? World.voxel_scene(17845293n, await readFile(cityBin)) : new World(17845293n, 2, undefined);
world.take_changes().free?.();
const STEPS = Number(stepsArg);
const edits = scene === "f4" ? [] : Array.from({ length: 120 }, (_, i) => ({ step: 1 + 10 * i, cell: [28 + 9 * (i % 12), 37, 12 + 10 * Math.floor(i / 12)] }));
const LIN = 0.05 / 60, ANG = 0.1 / 60;
const state = new Map(); // id -> { pose, lastMoved, born }
const waits = []; let vanished = 0, next = 0, rep, lastEdit = scene === "f4" ? 30 : 1191, lastMotionAnywhere = 0;
for (let step = 1; step <= STEPS; step++) {
  if (scene === "f4" && step === 30) world.submit_sphere(238, 40, 266, 10, 2.0);
  while (edits[next]?.step === step) { const [x, y, z] = edits[next].cell; world.submit_sphere(x, y, z, 5, 2); next++; }
  rep = JSON.parse(world.step()); world.take_changes().free?.();
  const snap = world.bodies(); const ids = snap.ids(), poses = snap.poses(); snap.free?.();
  const seen = new Set();
  for (let i = 0; i < ids.length; i++) {
    const id = ids[i], p = poses.subarray(7 * i, 7 * i + 7); seen.add(id);
    const s = state.get(id);
    if (!s) { state.set(id, { pose: Float32Array.from(p), lastMoved: step, born: step }); lastMotionAnywhere = step; continue; }
    const d = Math.hypot(p[0] - s.pose[0], p[1] - s.pose[1], p[2] - s.pose[2]);
    const dot = Math.min(1, Math.abs(p[3] * s.pose[3] + p[4] * s.pose[4] + p[5] * s.pose[5] + p[6] * s.pose[6]));
    if (d > LIN || 2 * Math.acos(dot) > ANG) { s.lastMoved = step; lastMotionAnywhere = step; }
    s.pose.set(p);
  }
  const returned = new Set((rep.returnTransfers ?? []).map(t => t.bodyId));
  for (const [id, s] of [...state]) if (!seen.has(id)) { if (returned.has(id)) waits.push({ id, wait: step - s.lastMoved, step }); else vanished++; state.delete(id); }
}
const q = (a, f) => a.length ? a[Math.min(a.length - 1, Math.floor(a.length * f))] : "-";
const w = waits.map(x => x.wait).sort((a, b) => a - b);
const bucket = (lo, hi) => w.filter(x => x >= lo && x <= hi).length;
console.log(`Szene ${scene}, ${STEPS} Schritte, letzter Eingriff in Schritt ${lastEdit}, letzte Lageaenderung eines Koerpers in Schritt ${lastMotionAnywhere}`);
console.log(`Zurueckgefuehrte Koerper: ${w.length}. Wartezeit vom letzten bewegten Schritt bis fest: Median ${q(w, 0.5)}, 95 % ${q(w, 0.95)}, laengste ${w.length ? w[w.length - 1] : "-"} Schritte`);
console.log(`   bis 60 Schritte: ${bucket(0, 60)}, 61 bis 120: ${bucket(61, 120)}, 121 bis 300: ${bucket(121, 300)}, 301 bis 600: ${bucket(301, 600)}, ueber 600: ${bucket(601, 1e9)}`);
const open = [...state.values()].map(s => STEPS - s.lastMoved).sort((a, b) => a - b);
console.log(`Am Ende noch Koerper: ${open.length} (Zellen ${rep.bodyCells}); davon liegen ${open.filter(x => x > 120).length} seit ueber 120 Schritten still, ${open.filter(x => x > 600).length} seit ueber 600; laengste offene Wartezeit ${open.length ? open[open.length - 1] : 0} Schritte, Median ${q(open, 0.5)}`);
console.log(`Ohne Rueckfuehrung verschwunden (zerbrochen oder aus der Welt gefallen): ${vanished}. Pakete am Ende ${rep.flightPackets}, aeltestes Paket ${rep.oldestPacketWaitSteps} Schritte, aktive lose Zellen ${rep.looseActiveCells}, verloren ${rep.implicitLostCellsTotal}`);
