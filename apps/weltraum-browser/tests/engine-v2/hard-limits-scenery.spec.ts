import { expect } from "@playwright/test";
import { writeFile } from "node:fs/promises";
import { test, assertDarkCover } from "./covered-page";
import { recordWorkerReplay, verifyWorkerReplay } from "./replay";
import { expectRx7900Xtx } from "./rx-adapter";
import { armSceneFrameReadback, installSceneFrameReadback, readSceneFrameDifferences } from "./scene-frames";
import type { WorkerCommand, WorkerUpdate } from "../../src/engine-v2/protocol";
import cityCatalog from "../../src/engine-v2/city/city-block.json" with { type: "json" };

interface ParticleMaterialProbe {
  emitted: Record<string, { coreId: number; paletteId: number; particles: number; cells: number; lastStep: number }>;
  sample?: { x: number; y: number; alpha: number; color: string; rgba: number[]; png: string };
}

declare global {
  interface Window {
    __stepScenery?: () => void;
    __particleMaterialProbe?: ParticleMaterialProbe;
  }
}

for (const threads of [0, 6]) {
  test(`Sprengplatz Kugelkontrolle SIMD ${threads}T`, async ({ page, browser }, testInfo) => {
    test.skip(process.env.HESTIA_V2_GPU !== "rx" || process.env.HESTIA_V2_DARK_COVER !== "1", "Covered RX measurement");
    const cell = [112, 51, 80] as const;
    await recordWorkerReplay(page, true);
    await installSceneFrameReadback(page);
    await page.addInitScript(cell => {
      const post = Worker.prototype.postMessage;
      Worker.prototype.postMessage = function(this: Worker, ...args: [unknown, (Transferable[] | StructuredSerializeOptions)?]) {
        const command = args[0] as WorkerCommand;
        if (command?.type === "start" && command.measure && command.wasmUrl) {
          args[0] = { ...command, manualSteps: true, stateHashStep: 210,
            scheduledEdits: [{ step: 75, kind: "sphere", cell, radius: 14, impulse: 2 }] };
          window.__stepScenery = () => this.postMessage({ type: "advance-step" } satisfies WorkerCommand);
        }
        return Reflect.apply(post, this, args);
      };
    }, cell);
    await page.goto(`/?engineV2=sprengplatz&measure=1&simd=1&gpu=rx&kernThreads=${threads}`);
    await expect(page.locator(".sprengplatz")).toHaveAttribute("data-state", "ready", { timeout: 45_000 });
    const meta = await page.evaluate(() => ({
      adapter: window.__engineV2!.adapter, core: window.__engineV2!.core, visibility: document.visibilityState,
    }));
    expectRx7900Xtx(meta.adapter);
    expect(meta.visibility).toBe("visible");
    expect(meta.core).toMatchObject({ simd: true, threads, reason: "address" });
    await assertDarkCover(page);
    const frames = [];
    let previous = 0;
    for (const step of [74, 105, 165, 210]) {
      const count = step - previous;
      await page.evaluate(count => { for (let i = 0; i < count; i++) window.__stepScenery!(); }, count);
      await page.waitForFunction(step => window.__engineV2!.steps.at(-1)?.report.step === step, step);
      await armSceneFrameReadback(page, step);
      const { frameSamples, images } = await readSceneFrameDifferences(page, true);
      expect(frameSamples.every(frame => frame.step === step)).toBe(true);
      const file = `kugel-${step}.png`;
      await writeFile(testInfo.outputPath(file), Buffer.from(images![0], "base64"));
      frames.push({ ...frameSamples[0], file });
      previous = step;
    }
    const end = await page.evaluate(() => {
      const { fatal, steps } = window.__engineV2!;
      const applied = steps.filter(step => step.report.removedCells > 0);
      return { fatal, hash: steps.at(-1)?.report.stateHash, removed: steps.at(-1)?.report.directRemovedCellsTotal,
        offeredAt: steps.find(step => step.edits.includes("sphere"))?.report.step,
        firstRemovedAt: applied[0]?.report.step, lastRemovedAt: applied.at(-1)?.report.step };
    });
    expect(end.fatal).toBeUndefined();
    expect(end.offeredAt).toBe(75);
    expect(end.firstRemovedAt).toBeGreaterThanOrEqual(75);
    expect(end.removed).toBe(4992);
    expect(end.hash).toMatch(/^[a-f0-9]{16}$/);
    await verifyWorkerReplay(page, testInfo);
    await writeFile(testInfo.outputPath("kugelkontrolle.json"), JSON.stringify({
      ...meta, browser: browser.version(), cell, radius: 14, impulse: 2, editStep: 75, endStep: 210, end, frames,
    }, null, 2));
  });
}

test("Stadtblock Partikelmaterial im Canvas", async ({ page }, testInfo) => {
  test.skip(process.env.HESTIA_V2_GPU !== "rx", "RX measurement");
  const palette = Object.fromEntries(cityCatalog.materials.map(({ id, rgb, name }) => [id, {
    name, rgb, color: "#" + rgb.map(channel => channel.toString(16).padStart(2, "0")).join(""),
  }]));
  await page.addInitScript(palette => {
    const probe: ParticleMaterialProbe = { emitted: {} };
    window.__particleMaterialProbe = probe;
    const post = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function(this: Worker, ...args: [unknown, (Transferable[] | StructuredSerializeOptions)?]) {
      const command = args[0] as WorkerCommand;
      if (command?.type === "start" && command.terrain === "stadtblock") {
        this.addEventListener("message", ({ data }: MessageEvent<WorkerUpdate>) => {
          if (data.type !== "step") return;
          const { particleMaterialIds, particlePaletteIds, particleCellCounts } = data.changes;
          if (!particleCellCounts.length) return;
          if (particleMaterialIds.length !== particleCellCounts.length || particlePaletteIds?.length !== particleCellCounts.length) {
            throw new Error("Missing material or palette ID for a city particle");
          }
          for (const [index, cells] of particleCellCounts.entries()) {
            const coreId = particleMaterialIds[index], paletteId = particlePaletteIds[index];
            const stock = probe.emitted[`${coreId}:${paletteId}`] ??= { coreId, paletteId, particles: 0, cells: 0, lastStep: 0 };
            stock.particles++;
            stock.cells += cells;
            stock.lastStep = data.report.step;
          }
        });
      }
      return Reflect.apply(post, this, args);
    };
    const fill = CanvasRenderingContext2D.prototype.fillRect;
    CanvasRenderingContext2D.prototype.fillRect = function(x, y, w, h) {
      fill.call(this, x, y, w, h);
      if (probe.sample || !this.canvas.classList.contains("sprengplatz-particles") || w < 3 || h < 3 || this.globalAlpha < 0.75) return;
      const color = this.fillStyle;
      const expected = Object.values(probe.emitted).map(item => palette[item.paletteId]).find(material => material?.color === color);
      if (!expected) return;
      const point = this.getTransform().transformPoint({ x: x + w / 2, y: y + h / 2 });
      const px = Math.floor(point.x), py = Math.floor(point.y);
      if (px < 0 || px >= this.canvas.width || py < 0 || py >= this.canvas.height) return;
      const rgba = Array.from(this.getImageData(px, py, 1, 1).data);
      if (rgba[3] < 190 || expected.rgb.some((component, index) => Math.abs(rgba[index] - component) > 2)) return;
      probe.sample = { x: px, y: py, alpha: this.globalAlpha, color: expected.color, rgba,
        png: this.canvas.toDataURL("image/png").split(",")[1] };
    };
  }, palette);
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.goto("/?engineV2=stadtblock&stadtfall=F4&stadtschritt=hand&measure=1&simd=1&kernThreads=6");
  await expect(page.locator(".sprengplatz")).toHaveAttribute("data-state", "ready", { timeout: 45_000 });
  const meta = await page.evaluate(() => ({
    adapter: window.__engineV2!.adapter, core: window.__engineV2!.core, visibility: document.visibilityState,
  }));
  expectRx7900Xtx(meta.adapter);
  expect(meta.visibility).toBe("visible");
  expect(meta.core).toMatchObject({ simd: true, threads: 6, reason: "address" });
  for (let target = 8; target <= 400; target += 8) {
    const found = await page.evaluate(() => {
      if (window.__particleMaterialProbe!.sample) return true;
      const probe = window.__engineV2!;
      if (probe.fatal) throw new Error(probe.fatal);
      const advance = Reflect.get(window, "__stadtblockStep") as () => void;
      for (let i = 0; i < 8; i++) advance();
      return false;
    });
    if (found) break;
    await page.waitForFunction(step => window.__engineV2!.fatal || (window.__engineV2!.steps.at(-1)?.report.step ?? 0) >= step, target);
    await page.evaluate(() => new Promise(requestAnimationFrame));
  }
  const { emitted, sample } = await page.evaluate(() => window.__particleMaterialProbe!);
  const { png, ...pixel } = sample ?? {};
  await writeFile(testInfo.outputPath("partikelmaterial.json"), JSON.stringify({ ...meta, palette, emitted, pixel, errors }, null, 2));
  expect(errors).toEqual([]);
  expect(Object.values(emitted).some(item =>
    item.coreId > 0 && item.cells > 0 && palette[item.paletteId]?.color === sample?.color)).toBe(true);
  expect(png, "A visible canvas pixel matching a real city particle's palette ID").toBeDefined();
  await writeFile(testInfo.outputPath("partikel-canvas.png"), Buffer.from(png!, "base64"));
});
