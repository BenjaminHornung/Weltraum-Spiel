import type { Page } from "@playwright/test";

interface SceneFrameReadback {
  firstFrame: number;
  firstStep?: number;
  size?: [number, number];
  frames: { frame: number; step: number; at: number; rgba: Uint8ClampedArray<ArrayBuffer> }[];
}

declare global {
  interface Window { __engineV2FrameReadback?: SceneFrameReadback }
}

export async function installSceneFrameReadback(page: Page, firstFrame?: number) {
  await page.addInitScript(first => {
    if (first !== undefined) window.__engineV2FrameReadback = { firstFrame: first, frames: [] };
    let context: OffscreenCanvasRenderingContext2D | undefined;
    const requestAnimationFrame = window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame = callback => requestAnimationFrame(time => {
      const capture = window.__engineV2FrameReadback;
      const oldFrame = window.__engineV2?.frames.at(-1)?.frame;
      callback(time);
      const frame = window.__engineV2?.frames.at(-1);
      if (!capture || capture.frames.length >= 5 || !frame || frame.frame === oldFrame || frame.frame < capture.firstFrame) return;
      if (capture.firstStep !== undefined && frame.step < capture.firstStep) return;
      const canvas = document.querySelector<HTMLCanvasElement>(".sprengplatz canvas[aria-label]")!;
      if (!context || canvas.width !== context.canvas.width || canvas.height !== context.canvas.height) {
        context = new OffscreenCanvas(canvas.width, canvas.height).getContext("2d", { willReadFrequently: true })!;
      }
      capture.size ??= [canvas.width, canvas.height];
      context.drawImage(canvas, 0, 0);
      capture.frames.push({ frame: frame.frame, step: frame.step, at: performance.timeOrigin + performance.now(),
        rgba: context.getImageData(0, 0, canvas.width, canvas.height).data });
    });
  }, firstFrame);
}

export async function armSceneFrameReadback(page: Page, firstStep?: number) {
  await page.evaluate(firstStep => {
    window.__engineV2FrameReadback = { firstFrame: (window.__engineV2!.frames.at(-1)?.frame ?? 0) + 1, firstStep, frames: [] };
  }, firstStep);
}

export async function readSceneFrameDifferences(page: Page, includeImages = false) {
  await page.waitForFunction(() => (window.__engineV2FrameReadback?.frames.length ?? 0) === 5,
    undefined, { polling: 20, timeout: 10_000 });
  return page.evaluate(async includeImages => {
    const { frames, size } = window.__engineV2FrameReadback!;
    window.__engineV2FrameReadback = undefined;
    const [width, height] = size!;
    const [first, ...later] = frames;
    if (frames.some(({ frame, rgba }, index) => frame !== first.frame + index || rgba.length !== width * height * 4)) {
      throw new Error("Canvas readback must contain five consecutive scene frames at one resolution.");
    }
    const comparisons = later.map(({ frame, rgba }) => {
      let changed = 0, above10 = 0, maxChannelDifference = 0;
      const firstDifferences: { x: number; y: number; before: number[]; after: number[] }[] = [];
      for (let pixel = 0; pixel < rgba.length; pixel += 4) {
        const diff = Math.max(Math.abs(rgba[pixel] - first.rgba[pixel]), Math.abs(rgba[pixel + 1] - first.rgba[pixel + 1]),
          Math.abs(rgba[pixel + 2] - first.rgba[pixel + 2]));
        if (diff > 0) {
          changed++;
          if (firstDifferences.length < 8) firstDifferences.push({ x: (pixel / 4) % width, y: Math.floor(pixel / 4 / width),
            before: Array.from(first.rgba.subarray(pixel, pixel + 3)), after: Array.from(rgba.subarray(pixel, pixel + 3)) });
        }
        if (diff > 10) above10++;
        maxChannelDifference = Math.max(maxChannelDifference, diff);
      }
      return { frame, changed, above10, maxChannelDifference, firstDifferences };
    });
    const changedPixels = Math.max(...comparisons.map(sample => sample.changed));
    const totalPixels = width * height;
    const distinctColors = new Set(new Uint32Array(first.rgba.buffer)).size;
    if (distinctColors < 100) throw new Error(`Canvas readback contains only ${distinctColors} colors.`);
    const images = includeImages ? await Promise.all([first, later[0]].map(async ({ rgba }) => {
      const canvas = new OffscreenCanvas(width, height);
      canvas.getContext("2d")!.putImageData(new ImageData(rgba, width, height), 0, 0);
      const blob = await canvas.convertToBlob({ type: "image/png" });
      return new Promise<string>((resolve, reject) => {
        const reader = new FileReader();
        reader.onload = () => resolve(String(reader.result).split(",")[1]);
        reader.onerror = () => reject(reader.error);
        reader.readAsDataURL(blob);
      });
    })) : undefined;
    return { frameSamples: frames.map(({ frame, step, at }) => ({ frame, step, at })), comparisons,
      changedPixels, totalPixels, changedShare: changedPixels / totalPixels, distinctColors, images };
  }, includeImages);
}
