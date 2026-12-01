import type { Page } from "@playwright/test";
import { writeFile } from "node:fs/promises";
import type { WorkerCommand } from "../../src/engine-v2/protocol";
import { armSceneFrameReadback, readSceneFrameDifferences } from "./scene-frames";

export async function installMeshCounter(page: Page) {
  await page.addInitScript(() => {
    const createdAt: number[] = [];
    Object.defineProperty(window, "__engineV2MeshBuilds", { value: createdAt });
    const createBuffer = GPUDevice.prototype.createBuffer;
    GPUDevice.prototype.createBuffer = function (descriptor: GPUBufferDescriptor) {
      const buffer = createBuffer.call(this, descriptor);
      // The current Engine V2 renderer creates one vertex buffer per nonempty terrain or body mesh.
      if (descriptor.usage === (GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST)) {
        createdAt.push(performance.timeOrigin + performance.now());
      }
      return buffer;
    };
  });
}


export async function observeRest(page: Page, imagePaths: [string, string]) {
  const meshBuildsBeforeRest = await page.evaluate(() => {
    const worker = Reflect.get(window, "__engineV2ObservedWorker") as Worker;
    worker.postMessage({ type: "observe-rest" } satisfies WorkerCommand);
    return (Reflect.get(window, "__engineV2MeshBuilds") as number[]).length;
  });
  if (meshBuildsBeforeRest === 0) throw new Error("No Engine V2 mesh allocations were detected before the rest observation.");
  const recentIdle = () => {
    const probe = window.__engineV2!;
    if (probe.fatal) throw new Error(probe.fatal);
    const recent = probe.steps.slice(-120);
    return recent.length === 120 && recent.at(-1)?.report.restPoseDelta &&
      recent.every(({ report, changes }) => report.movingBodies === 0 && changes.particles === 0)
      ? performance.timeOrigin + performance.now() : false;
  };
  const idle = await page.waitForFunction(recentIdle, undefined, { polling: 100, timeout: 30_000 }).catch(error => {
    if (error instanceof Error && error.name === "TimeoutError") return undefined;
    throw error;
  });
  const startAt = idle ? await idle.jsonValue() as number : await page.evaluate(() => performance.timeOrigin + performance.now());
  const waitUntil = (at: number) => page.waitForFunction(target => performance.timeOrigin + performance.now() >= target,
    at, { polling: 10, timeout: 15_000 });
  await waitUntil(startAt + 8000);
  await armSceneFrameReadback(page);
  const { images, ...pixels } = await readSceneFrameDifferences(page, true);
  await Promise.all(imagePaths.map((path, index) => writeFile(path, Buffer.from(images![index], "base64"))));
  const captureEnd = pixels.frameSamples.at(-1)!.at;
  const endAt = startAt + Math.max(10, Math.ceil((captureEnd - startAt) / 1000)) * 1000;
  await waitUntil(endAt);
  const seconds = await page.evaluate(({ startAt, endAt }) => {
    const samples = window.__engineV2!.steps;
    const meshBuilds = Reflect.get(window, "__engineV2MeshBuilds") as number[];
    return Array.from({ length: (endAt - startAt) / 1000 }, (_, second) => {
      const start = startAt + second * 1000;
      const inSecond = (at: number) => start <= at && at < start + 1000;
      const steps = samples.filter(sample => inSecond(sample.endedAt));
      const maximum = (values: number[]) => values.length ? Math.max(...values) : null;
      const sumReported = (values: number[]) => values.length ? values.reduce((sum, value) => sum + value, 0) : null;
      const poses = steps.flatMap(({ report }) => report.restPoseDelta ? [report.restPoseDelta] : []);
      return { second, steps: steps.length, poseSamples: poses.length,
        bodyPairsCompared: poses.reduce((sum, pose) => sum + pose.comparedBodies, 0),
        bodyMembershipChanges: poses.reduce((sum, pose) => sum + pose.membershipChanges, 0),
        maxTranslationPerStepMm: maximum(poses.map(pose => pose.translationMm)),
        maxRotationPerStepDegrees: maximum(poses.map(pose => pose.rotationDegrees)),
        maxTranslationMmPerSecond: maximum(poses.map(pose => 60 * pose.translationMm)),
        maxRotationDegreesPerSecond: maximum(poses.map(pose => 60 * pose.rotationDegrees)),
        movingBodiesPeak: maximum(steps.map(({ report }) => report.movingBodies)),
        quietAwakePeak: maximum(steps.flatMap(({ report }) => report.quietAwakeBodies ?? [])),
        maxQuietPoseDeltaMmPerSecond: maximum(steps.flatMap(({ report }) => report.maxQuietPoseDeltaMmPerSecond ?? [])),
        maxCorePoseDeltaMmPerSecond: maximum(steps.flatMap(({ report }) => report.maxPoseDeltaMmPerSecond ?? [])),
        blockMessages: steps.reduce((sum, { changes }) => sum + changes.blocks, 0),
        blocksWithChangedCells: sumReported(steps.flatMap(({ report }) => report.changedTerrainBlocks ?? [])),
        suppressedBlockMessages: sumReported(steps.flatMap(({ report }) => report.unchangedDirtyBlocksSuppressed ?? [])),
        newParticles: steps.reduce((sum, { changes }) => sum + changes.particles, 0),
        meshBuilds: meshBuilds.filter(inSecond).length };
    });
  }, { startAt, endAt });
  const continuousRest = Boolean(idle) && seconds.every(second => second.steps > 0 && second.movingBodiesPeak === 0 && second.newParticles === 0);
  const pageVisible = await page.evaluate(({ startAt, endAt }) => {
    const visibility = Reflect.get(window, "__hestiaTestVisibility") as { state: string; at: number }[];
    return visibility.filter(event => event.at <= startAt).at(-1)?.state === "visible" &&
      !visibility.some(event => event.at > startAt && event.at <= endAt && event.state !== "visible");
  }, { startAt, endAt });
  const gpu = await page.evaluate(start => {
    // Use the first seven seconds, before the Canvas readbacks at second eight.
    const samples = window.__engineV2!.frames.filter(({ submittedAt }) => submittedAt >= start && submittedAt < start + 7000)
      .flatMap(frame => frame.gpu ? [frame.gpu] : []);
    const p95 = (values: number[]) => values.sort((a, b) => a - b)[Math.ceil(values.length * 0.95) - 1] ?? null;
    return { samples: samples.length, lightP95Ms: p95(samples.map(sample => sample.halfLightMs)),
      composeP95Ms: p95(samples.map(sample => sample.composeMs)),
      lightAndComposeP95Ms: p95(samples.map(sample => sample.halfLightMs + sample.composeMs)) };
  }, startAt);
  return { available: true as const, continuousRest, pageVisible, meshBuildsBeforeRest, startAt, endAt, seconds,
    reason: idle ? undefined : "No 120 consecutive steps without motion and new particles", pixels, gpu };
}
