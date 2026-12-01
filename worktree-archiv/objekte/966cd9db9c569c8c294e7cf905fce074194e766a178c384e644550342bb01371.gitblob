const status = document.querySelector("#status");
const sleep = duration => new Promise(resolve => setTimeout(resolve, duration));

window.runSimulation = async ({ scene, variant, steps, pilot, pileCase, edit }) => {
  const worker = new Worker("/worker.mjs", { type: "module" });
  function call(command) {
    return new Promise((resolve, reject) => {
      worker.onmessage = ({ data }) => data.error ? reject(new Error(data.error)) : resolve(data);
      worker.onerror = event => reject(new Error(event.message));
      worker.postMessage(command);
    });
  }
  try {
    status.value = "Initialisiere Dedicated Worker";
    const ready = await call({ type: "init", scene, variant, pileCase });
    status.value = "Simuliere";
    const start = performance.now();
    const stepTimes = [];
    const wasmMemory = [{ step: null, bytes: ready.memoryBeforeInit }, { step: 0, bytes: ready.memoryBytes }];
    const preludeSteps = edit ? 60 : 0;
    let stopReason = "stepLimit";
    for (let index = 0; index < steps; index++) {
      const wait = start + index * 1000 / 60 - performance.now();
      if (wait > 0) await sleep(wait);
      if (pilot && performance.now() - start >= 9750) {
        stopReason = "pilotWallLimit";
        break;
      }
      const result = await call({ type: "step", edit: index === preludeSteps ? edit : null });
      stepTimes.push(result.times);
      if (index === 0 || (index + 1) % 60 === 0) wasmMemory.push({ step: index + 1, bytes: result.memoryBytes });
      if (!pilot && (!edit || stepTimes.length >= preludeSteps + 1 + 300) && result.times.quietSteps >= 30) {
        stopReason = "restConfirmed";
        break;
      }
    }
    const elapsedMs = performance.now() - start;
    const result = await call({ type: "finish" });
    wasmMemory.push({ step: stepTimes.length, bytes: result.memoryBytes });
    status.value = `${stepTimes.length} Schritte abgeschlossen`;
    return { stepTimes, elapsedMs, requestedSteps: steps, wasmMemory, outcome: result.outcome,
      preludeSteps, editDescription: edit,
      stopReason, simulatedSeconds: stepTimes.length / 60,
      worker: ready.context, crossOriginIsolated: ready.crossOriginIsolated };
  } finally {
    worker.terminate();
  }
};
