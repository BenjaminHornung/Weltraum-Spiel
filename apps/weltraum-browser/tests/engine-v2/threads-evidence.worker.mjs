function submit(world, edit) {
  switch (edit.kind) {
    case "structure-blast": world.submit_structure_blast(); break;
    case "house-wall-hole": world.submit_house_wall_hole(); break;
    case "remove-support": world.submit_support_group(edit.index); break;
    case "sphere": world.submit_sphere(...edit.cell, edit.radius, edit.impulse); break;
    case "cut":
    case "grenade": world.submit(edit.kind === "cut" ? 0 : 1, ...edit.cell); break;
    default: throw new Error(`Unknown edit ${edit.kind}`);
  }
}

self.onmessage = async ({ data: { build, threads, jobs } }) => {
  try {
    const url = `/wasm/${build}/`;
    const pkg = await import(url + "hestia_core.js");
    const response = await fetch(url + "hestia_core_bg.wasm");
    if (!response.ok) throw new Error(`WASM fetch failed: ${response.status}`);
    const bytes = await response.arrayBuffer();
    const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
    const wasmSha256 = Array.from(digest, byte => byte.toString(16).padStart(2, "0")).join("");
    const simd = !build.endsWith("scalar");
    const { memory } = await pkg.default({ module_or_path: bytes });
    let poolInitMs;
    if (threads) {
      const start = performance.now();
      await pkg.initThreadPool(threads);
      poolInitMs = performance.now() - start;
    }
    const cases = [];
    for (const { name, replay, timing, stressLimit, capProbe } of jobs) {
      const world = new pkg.World(BigInt(replay.seed), replay.terrainId, replay.haufenCount);
      try {
        if (capProbe) {
          const limits = JSON.parse(world.work_limits());
          if (limits.activeLimit !== 256) throw new Error("Missing hard cap on initialization");
          let rejected = false;
          try { world.configure_work(limits.workBudgetMs, limits.particleThreshold, 480); }
          catch { rejected = true; }
          if (!rejected) throw new Error("Product build accepted the stress capacity");
        } else if (stressLimit) {
          const limits = JSON.parse(world.work_limits());
          world.configure_work(limits.workBudgetMs, limits.particleThreshold, stressLimit);
          if (JSON.parse(world.work_limits()).activeLimit !== stressLimit) throw new Error("Stress limit did not take effect");
        } else if (replay.workLimits) {
          const { workBudgetMs, particleThreshold, activeLimit } = replay.workLimits;
          world.configure_work(workBudgetMs, particleThreshold, activeLimit);
        }
        world.take_changes().free();
        const totalMs = [], physicsStepMs = [];
        let next = 0, hash, awakePeak = 0, residentPeak = 0;
        const before = new Date().toISOString();
        for (let step = 1; step <= replay.endStep; step++) {
          while (replay.commands[next]?.step === step) submit(world, replay.commands[next++]);
          const report = world.step();
          if (timing || stressLimit || capProbe) {
            const parsed = JSON.parse(report);
            awakePeak = Math.max(awakePeak, parsed.activeBodiesBeforePhysics, parsed.activeBodies);
            residentPeak = Math.max(residentPeak, parsed.bodyCount);
            if (timing) {
              totalMs.push(parsed.totalMs);
              physicsStepMs.push(parsed.physicsStepMs);
            }
          }
          if (step === replay.endStep) hash = world.state_hash();
          // The 2.3d pressure probe retained changes after initialization. Replays drain per step.
          if (!replay.probe) world.take_changes().free();
        }
        if (next !== replay.commands.length) throw new Error(`Unused inputs in ${name}`);
        if (capProbe && (residentPeak !== 256 || awakePeak > 256)) throw new Error("Capacity control did not reach or exceeded 256");
        cases.push({ name, hash, start: before, end: new Date().toISOString(),
          memoryBytes: memory.buffer.byteLength, ...(timing ? { totalMs, physicsStepMs, awakePeak } : {}),
          ...(stressLimit ? { stressLimit, awakePeak } : {}), ...(capProbe ? { awakePeak, residentPeak } : {}) });
      } finally {
        world.free();
      }
    }
    self.postMessage({ build, simd, wasmSha256, threads, poolInitMs, crossOriginIsolated: self.crossOriginIsolated, cases });
  } catch (error) {
    self.postMessage({ error: String(error.stack ?? error) });
  }
};
