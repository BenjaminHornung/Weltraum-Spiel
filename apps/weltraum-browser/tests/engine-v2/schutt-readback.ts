import type { Page } from "@playwright/test";
import { appendFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout } from "node:timers/promises";

type Probe = NonNullable<Window["__engineV2"]>;
type Capture = { name: string; step: number; frame: number; png?: string; error?: string };

export async function collectSchuttSteps(page: Page, target: number) {
  const steps: Probe["steps"] = [];
  for (let from = 0; from < target; from += 120) {
    try {
      const chunk = await page.evaluate(({ from, target }) =>
        window.__engineV2!.steps.slice(from, Math.min(from + 120, target)), { from, target });
      if (chunk.length !== Math.min(120, target - from)) throw new Error(`Incomplete Schutt step chunk at ${from + 1}`);
      steps.push(...chunk);
    } catch (error) {
      return { steps, captureError: String(error) };
    }
  }
  return { steps };
}

export function collectSchuttCheckpoints(page: Page, folder: string, name: string) {
  const abort = new AbortController();
  const log = (entry: object) => appendFile(join(folder, `${name}.progress.jsonl`), JSON.stringify(entry) + "\n");
  const seenImages = new Set<string>();
  const checkpoints = (async () => {
    let next = 120;
    while (!abort.signal.aborted) {
      try {
        await setTimeout(1000, undefined, { signal: abort.signal });
        const checkpoint = await page.evaluate(({ next, seen }) => {
          const probe = window.__engineV2;
          if (!probe) return null;
          const last = probe.steps.at(-1);
          const step = last?.report.step ?? 0;
          const pictures = (Reflect.get(window, "__schuttPictures") ?? []) as Capture[];
          const ready = pictures.find(picture => picture.png && !seen.includes(picture.name));
          // Keep the last 120 steps of flight and work counters in each checkpoint.
          const recent = step >= next ? probe.steps.slice(-120).map(({ report: row }) => ({
            step: row.step, totalMs: row.totalMs, physicsMs: row.physicsMs,
            displayProjectionMs: row.displayProjectionMs, workUnits: row.workUnits, looseCells: row.looseCells,
            looseActiveCells: row.looseActiveCells, particleCells: row.particleCells, flightPackets: row.flightPackets,
            oldestPacketWaitSteps: row.oldestPacketWaitSteps, activeBodies: row.activeBodies,
            releaseQueueLength: row.releaseQueueLength, depositedCellsTotal: row.depositedCellsTotal,
          })) : undefined;
          return {
            step, url: location.href, fatal: probe.fatal, recent,
            lastReport: recent ? last?.report : undefined, frame: recent ? probe.frames.at(-1) : undefined,
            ready,
          };
        }, { next, seen: [...seenImages] });
        if (!checkpoint) continue;
        const { ready, ...observation } = checkpoint;
        if (observation.recent || observation.fatal) {
          await log({ ...observation, at: new Date().toISOString() });
          next = checkpoint.step + 600;
        }
        if (ready?.png) {
          const { png, ...image } = ready;
          const file = `${name}-checkpoint-${image.name}-step-${image.step}.png`;
          await writeFile(join(folder, file), Buffer.from(png, "base64"), { flag: "wx" });
          await log({ image, file, at: new Date().toISOString() });
          seenImages.add(image.name);
        }
      } catch (error) {
        if (!abort.signal.aborted) await log({ captureError: String(error), at: new Date().toISOString() });
        break;
      }
    }
  })();
  return async () => {
    abort.abort();
    await checkpoints;
  };
}
