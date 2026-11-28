import loadWasm, { init, step, finish } from "/kern.js";

let wasm;

self.onmessage = async event => {
  const enteredAt = performance.now();
  try {
    const command = event.data;
    switch (command.type) {
      case "init": {
        wasm = await loadWasm({ module_or_path: "/kern_bg.wasm" });
        const memoryBeforeInit = wasm.memory.buffer.byteLength;
        init(command.scene, command.variant, command.pileCase);
        self.postMessage({ memoryBeforeInit, memoryBytes: wasm.memory.buffer.byteLength,
          context: self.constructor.name, crossOriginIsolated: self.crossOriginIsolated });
        break;
      }
      case "step": {
        const payload = command.edit ? JSON.stringify(command.edit) : "";
        const times = JSON.parse(step(enteredAt, payload));
        self.postMessage({ times, memoryBytes: wasm.memory.buffer.byteLength });
        break;
      }
      case "finish":
        self.postMessage({ outcome: JSON.parse(finish()), memoryBytes: wasm.memory.buffer.byteLength });
        break;
      default:
        throw new Error(`Unknown message: ${command.type}`);
    }
  } catch (error) {
    self.postMessage({ error: error.stack ?? String(error) });
  }
};
