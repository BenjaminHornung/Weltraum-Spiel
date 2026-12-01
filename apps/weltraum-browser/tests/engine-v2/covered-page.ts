import { expect, test as base, type Page } from "@playwright/test";
import { writeFile } from "node:fs/promises";

declare global {
  interface Window { __coveredCanvasPng?: (selector: string) => Promise<string> }
}

// Put the opaque cover in the document before Chrome parses any application code.
export const test = base.extend({
  page: async ({ page }, use) => {
    if (process.env.HESTIA_V2_DARK_COVER === "1") {
      await page.addInitScript(() => {
        let pending: { selector: string; resolve: (value: string) => void } | undefined;
        window.__coveredCanvasPng = selector => new Promise((resolve, reject) => {
          if (pending) throw new Error("Overlapping product image captures");
          pending = { selector, resolve };
          setTimeout(() => {
            if (pending?.resolve === resolve) { pending = undefined; reject(new Error("No nonempty scene frame for " + selector)); }
          }, 8000);
        });
        const raf = window.requestAnimationFrame.bind(window);
        window.requestAnimationFrame = callback => raf(time => {
          const previous = window.__engineV2?.frames.at(-1)?.frame;
          callback(time);
          if (!pending || (window.__engineV2 && previous === window.__engineV2.frames.at(-1)?.frame)) return;
          const canvas = document.querySelector<HTMLCanvasElement>(pending.selector);
          if (!canvas || !canvas.width || !canvas.height) return;
          const sample = new OffscreenCanvas(48, 48).getContext("2d")!;
          sample.drawImage(canvas, 0, 0, 48, 48);
          const colors = new Uint32Array(sample.getImageData(0, 0, 48, 48).data.buffer);
          if (new Set(colors).size < 2) return;
          pending.resolve(canvas.toDataURL("image/png").split(",")[1]);
          pending = undefined;
        });
      });
      await page.route("**/*", async route => {
        if (route.request().resourceType() !== "document") return route.continue();
        const response = await route.fetch();
        const html = await response.text();
        if (!/<head\b[^>]*>/i.test(html)) throw new Error("Cannot install dark cover before navigation");
        const cover = '<style>html{background:#17191b!important;color-scheme:dark}html::after{content:"";position:fixed;inset:0;z-index:2147483647;background:#17191b;pointer-events:none}</style>';
        await route.fulfill({ response, body: html.replace(/<head\b[^>]*>/i, head => head + cover) });
      });
    }
    await use(page);
  },
});

export async function saveProductImage(page: Page, path: string, selector = ".sprengplatz canvas[aria-label]") {
  if (process.env.HESTIA_V2_DARK_COVER !== "1") return page.screenshot({ path });
  const image = Buffer.from(await page.evaluate(selector => window.__coveredCanvasPng!(selector), selector), "base64");
  await writeFile(path, image);
  return image;
}

export async function assertDarkCover(page: Page) {
  const png = await page.screenshot();
  const uniform = await page.evaluate(async data => {
    const image = new Image();
    image.src = "data:image/png;base64," + data;
    await image.decode();
    const ctx = new OffscreenCanvas(image.width, image.height).getContext("2d")!;
    ctx.drawImage(image, 0, 0);
    const rgba = ctx.getImageData(0, 0, image.width, image.height).data;
    for (let i = 0; i < rgba.length; i += 4) {
      if (rgba[i] !== 23 || rgba[i + 1] !== 25 || rgba[i + 2] !== 27 || rgba[i + 3] !== 255) return false;
    }
    return true;
  }, png.toString("base64"));
  expect(uniform, "opaque dark viewport").toBe(true);
}
