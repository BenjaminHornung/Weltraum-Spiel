import { auditMaterials, auditSchuttStep, stockSummary, WorkAudit } from "./schutt-audit.mjs";

self.onmessage = async ({ data }) => {
  try {
    if (data.type !== "start" || data.replay?.format !== "hestia-replay/1") {
      throw new Error("Schutt replay observer requires a normal product replay start");
    }
    // Both imports resolve the same WASM module. Observe reports the replay discards on its way to the end hash.
    const { World } = await import(data.wasmUrl);
    const step = World.prototype.step;
    const checked = [];
    const progress = new WorkAudit();
    let initial, previous;
    World.prototype.step = function (...args) {
      const serialized = Reflect.apply(step, this, args);
      const report = JSON.parse(serialized);
      const errors = [...auditMaterials(report, initial, previous), ...auditSchuttStep(report, true)];
      progress.add(report);
      previous = report.materialBalance;
      initial ??= report.materialBalance;
      if (report.step !== checked.length + 1) errors.push("nonconsecutive product replay step");
      checked.push(errors.length ? { step: report.step, errors } : { step: report.step });
      if (report.step === data.replay.endStep) {
        self.postMessage({ type: "schutt-replay-audit", checked, balancesAtEnd: stockSummary(report),
          progress: progress.result(),
          pass: checked.length === data.replay.endStep && !checked.some(row => row.errors) });
      }
      return serialized;
    };
    await import("/src/engine-v2/simulation.worker.ts");
    await self.onmessage({ data });
  } catch (error) {
    self.postMessage({ type: "error", message: String(error.stack ?? error) });
  }
};
