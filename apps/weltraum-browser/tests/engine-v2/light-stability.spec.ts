import { expect } from "@playwright/test";
import { assertDarkCover, test } from "./covered-page";
import { writeFile } from "node:fs/promises";
import { armSceneFrameReadback, installSceneFrameReadback, readSceneFrameDifferences } from "./scene-frames";
import { expectRx7900Xtx } from "./rx-adapter";

const gpu = process.env.HESTIA_V2_GPU;
const scenarios = [
  { name: "Haus", route: "einsturz&bauwerk=haus", canvas: "Haus" },
  { name: "Sprengplatz", route: "sprengplatz", canvas: "Sprengplatz" },
  { name: "Sprengplatz, flacher Fernblick", route: "sprengplatz", canvas: "Sprengplatz", far: true },
];

for (const scenario of scenarios) {
  test(`Lichtruhe ${scenario.name}`, async ({ page }, testInfo) => {
    const query = `/?engineV2=${scenario.route}&measure=1${gpu ? `&gpu=${gpu}` : ""}`;
    await installSceneFrameReadback(page, scenario.far ? undefined : 4);
    await page.bringToFront();
    await page.goto(query);
    await expect(page.locator(".sprengplatz")).toHaveAttribute("data-state", "ready", { timeout: 30_000 });
    const adapter = await page.evaluate(() => window.__engineV2!.adapter);
    expect(adapter?.isFallbackAdapter).toBe(false);
    if (gpu === "rx") expectRx7900Xtx(adapter);
    else if (gpu) expect(adapter?.device.toLowerCase()).toBe(gpu === "arc" ? "0x7d51" : "0x2db9");

    if (scenario.far) {
      const center = await page.getByLabel(scenario.canvas, { exact: true }).boundingBox();
      const x = center!.x + center!.width / 2, y = center!.y + center!.height / 2;
      await page.mouse.move(x, y);
      await page.mouse.down({ button: "right" });
      await page.mouse.move(x, y - 118);
      await page.mouse.up({ button: "right" });
      const lastFrame = await page.evaluate(() => window.__engineV2!.frames.at(-1)!.frame);
      await page.waitForFunction(frame => (window.__engineV2!.frames.at(-1)?.frame ?? 0) >= frame + 4, lastFrame);
      await armSceneFrameReadback(page);
    }

    const { images, ...pixels } = await readSceneFrameDifferences(page, true);
    if (process.env.HESTIA_V2_DARK_COVER === "1") await assertDarkCover(page);
    await writeFile(testInfo.outputPath("frame-n.png"), Buffer.from(images![0], "base64"));
    await writeFile(testInfo.outputPath("frame-n-1.png"), Buffer.from(images![1], "base64"));

    const firstTimingFrame = await page.evaluate(() => window.__engineV2!.frames.at(-1)!.frame + 1);
    await page.waitForFunction(first => (window.__engineV2!.frames.at(-1)?.frame ?? 0) >= first + 124, firstTimingFrame);
    const timings = await page.evaluate(first => window.__engineV2!.frames
      .filter(frame => frame.frame >= first && frame.frame < first + 120)
      .flatMap(frame => frame.gpu ? [frame.gpu] : []), firstTimingFrame);
    const p95 = (values: number[]) => values.sort((a, b) => a - b)[Math.ceil(values.length * 0.95) - 1];
    const gpuP95 = {
      lightMs: p95(timings.map(sample => sample.halfLightMs)),
      composeMs: p95(timings.map(sample => sample.composeMs)),
      lightAndComposeMs: p95(timings.map(sample => sample.halfLightMs + sample.composeMs)),
      frameMs: p95(timings.map(sample => sample.frameMs)),
    };
    await writeFile(testInfo.outputPath("light-stability.json"), JSON.stringify({ adapter, pixels, gpuP95, timings }, null, 2));
    if (!scenario.far) expect(pixels.frameSamples[0].frame).toBe(4);
    expect(pixels.comparisons.map(sample => sample.changed)).toEqual([0, 0, 0, 0]);
    if (gpu) {
      expect(timings.length).toBeGreaterThan(60);
      if (gpu !== "rx") expect(gpuP95.lightMs).toBeLessThanOrEqual(gpu === "arc" ? 8 : 4);
    }
  });
}
