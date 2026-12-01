import { createHash } from "node:crypto";
import { writeFile } from "node:fs/promises";
import { expect, type Page, type TestInfo } from "@playwright/test";
import type { EngineReplay } from "../../src/engine-v2/simulation.worker";
import type { WorkerCommand } from "../../src/engine-v2/protocol";

type Start = Extract<WorkerCommand, { type: "start" }>;

declare global {
  interface Window {
    __replayProbe?: {
      requestCheckpoint(): void;
      capture(): Promise<EngineReplay>;
      repeat(replay: EngineReplay): Promise<EngineReplay>;
      wasmUrl: string;
    };
  }
}

export async function recordWorkerReplay(page: Page, manualSteps = false) {
  await page.addInitScript(manualSteps => {
    const NativeWorker = window.Worker;
    window.Worker = class extends NativeWorker {
      constructor(url: string | URL, options?: WorkerOptions) {
        super(url, options);
        const post = this.postMessage.bind(this);
        this.postMessage = (input: unknown, transfer?: StructuredSerializeOptions | Transferable[]) => {
          const start = input as Start;
          if (start?.type !== "start" || !start.measure || !start.wasmUrl) return Reflect.apply(post, this, [input, transfer]);
          let checkpoint: EngineReplay | undefined;
          let requested: ((value: EngineReplay) => void) | undefined;
          let failure: Error | undefined;
          let rejectCapture: ((error: Error) => void) | undefined;
          const fail = (message: string) => {
            failure = new Error(message);
            rejectCapture?.(failure);
          };
          this.addEventListener("error", event => fail(event.message));
          this.addEventListener("message", ({ data }) => {
            if (data.type === "error") fail(data.message);
            if (data.report?.replay) {
              checkpoint = data.report.replay;
              requested?.(data.report.replay);
            }
          });
          window.__replayProbe = {
            requestCheckpoint: () => post({ type: "capture-replay" }),
            wasmUrl: new URL("hestia_core_bg.wasm", start.wasmUrl).href,
            capture: async () => {
              if (failure) throw failure;
              const recording = checkpoint ?? await new Promise<EngineReplay>((resolve, reject) => {
                requested = resolve;
                rejectCapture = reject;
                post({ type: "capture-replay" });
                if (manualSteps) post({ type: "advance-step" });
              });
              this.terminate();
              return recording;
            },
            repeat: recording => new Promise<EngineReplay>((resolve, reject) => {
              const replica = new NativeWorker(url, options);
              replica.onmessage = ({ data }) => {
                if (data.type === "error") {
                  replica.terminate();
                  reject(new Error(data.message));
                } else if (data.report?.replay) {
                  replica.terminate();
                  resolve(data.report.replay);
                }
              };
              replica.onerror = event => {
                replica.terminate();
                reject(new Error(event.message));
              };
              replica.postMessage({ ...start, replay: recording });
            }),
          };
          Reflect.apply(post, this, [{ ...start, recordReplay: true }, transfer]);
        };
      }
    };
  }, manualSteps);
}

export async function verifyWorkerReplay(page: Page, testInfo: TestInfo) {
  const first = await page.evaluate(() => window.__replayProbe!.capture());
  await writeFile(testInfo.outputPath("replay.json"), JSON.stringify(first, null, 2));
  const bytes = await page.request.get(await page.evaluate(() => window.__replayProbe!.wasmUrl));
  expect(bytes.ok()).toBe(true);
  expect(first.wasmSha256).toBe(createHash("sha256").update(await bytes.body()).digest("hex"));
  const observed = await page.evaluate(end => window.__engineV2!.steps
    .filter(({ report }) => report.step <= end)
    .flatMap(({ report, edits }) => edits.map(kind => ({ step: report.step, kind }))), first.endStep);
  expect(first.commands.map(({ step, kind }) => ({ step, kind }))).toEqual(observed);
  const second = await page.evaluate(recording => window.__replayProbe!.repeat(recording), first);
  await writeFile(testInfo.outputPath("replay-result.json"), JSON.stringify({
    endStep: first.endStep, recorded: first.stateHash, repeated: second.stateHash, wasmSha256: first.wasmSha256,
  }, null, 2));
  expect(second).toEqual(first);
}
