import type { Page } from "@playwright/test";

export async function changedPixels(page: Page, before: Buffer, after: Buffer, position: { x: number; y: number }) {
  return page.evaluate(async ({ images, position }) => {
    const size = 120;
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = size;
    const context = canvas.getContext("2d", { willReadFrequently: true })!;
    const pixels = await Promise.all(images.map(async src => {
      const img = new Image();
      img.src = `data:image/png;base64,${src}`;
      await img.decode();
      // Each read is synchronous with its draw, so both images can use the same scratch canvas.
      context.drawImage(img, Math.round(position.x) - size / 2, Math.round(position.y) - size / 2,
        size, size, 0, 0, size, size);
      return context.getImageData(0, 0, size, size).data;
    }));
    let changed = 0;
    for (let index = 0; index < pixels[0].length; index += 4) {
      const difference = Math.abs(pixels[0][index] - pixels[1][index]) +
        Math.abs(pixels[0][index + 1] - pixels[1][index + 1]) + Math.abs(pixels[0][index + 2] - pixels[1][index + 2]);
      if (difference > 24) changed++;
    }
    return changed;
  }, { images: [before.toString("base64"), after.toString("base64")], position });
}
