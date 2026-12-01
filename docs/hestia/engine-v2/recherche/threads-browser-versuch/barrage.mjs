// Shared barrage driver: mirrors `sprengplatz hall-spheres probe` (native): hall scene (id 2),
// default work limits (no configure_work), seed 17845293 (the project's DEFAULT_SEED in wasm-repeat.mjs),
// step n (1-based): index=n-1; if index<1200 && index%10==0 -> sphere i=index/10 at
// [28+9*(i%12), 37, 12+10*(i/12)], radius 5, impulse 2.0. 1800 steps total (1200 input + 600 quiet).
export function runBarrage(World, { seed = 17845293n, steps = 1800 } = {}) {
  const world = new World(seed, 2, 200);
  world.take_changes().free();
  const wall = [], phys = [], total = [];
  let firstReport = null, lastReport = null;
  for (let step = 1; step <= steps; step++) {
    const index = step - 1;
    if (index < 1200 && index % 10 === 0) {
      const i = index / 10;
      world.submit_sphere(28 + 9 * (i % 12), 37, 12 + 10 * Math.floor(i / 12), 5, 2.0);
    }
    const t0 = performance.now();
    const json = world.step();
    wall.push(performance.now() - t0);
    const r = JSON.parse(json);
    if (!firstReport) firstReport = r;
    lastReport = r;
    total.push(r.totalMs);
    phys.push(r.physicsStepMs ?? r.physicsMs ?? NaN);
  }
  const hash = world.state_hash();
  const stats = (a) => {
    const s = [...a].sort((x, y) => x - y);
    const q = (p) => s[Math.min(s.length - 1, Math.ceil(p * s.length) - 1)];
    return { sum: a.reduce((x, y) => x + y, 0), p50: q(0.5), p95: q(0.95), max: s[s.length - 1] };
  };
  const res = { hash, steps, wall: stats(wall), totalMs: stats(total), physics: stats(phys), lastReportKeys: Object.keys(lastReport) };
  world.free();
  return res;
}
