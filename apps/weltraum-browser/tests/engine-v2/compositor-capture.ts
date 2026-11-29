import type { Page } from "@playwright/test";

export interface CompositorFrame { data: string; at: number; receivedAt: number }

export async function recordCompositorFrames(page: Page) {
  const session = await page.context().newCDPSession(page);
  const frames: CompositorFrame[] = [];
  session.on("Page.screencastFrame", ({ data, metadata, sessionId }) => {
    void session.send("Page.screencastFrameAck", { sessionId }).catch(() => {});
    if (metadata.timestamp !== undefined) frames.push({ data, at: metadata.timestamp * 1000, receivedAt: Date.now() });
  });
  await session.send("Page.startScreencast", { format: "jpeg", quality: 75, maxWidth: 480, maxHeight: 270 });
  return async () => {
    await session.send("Page.stopScreencast");
    await session.detach();
    return frames;
  };
}

export async function locateEditInCompositorFrames(page: Page, frames: CompositorFrame[],
  endedAt: number, click: { x: number; y: number }) {
  return page.evaluate(async ({ frames, endedAt, click }) => {
    const samples = frames.filter(frame => frame.at >= endedAt - 700 && frame.at <= endedAt + 1500);
    const crop = new OffscreenCanvas(30, 30);
    const context = crop.getContext("2d", { willReadFrequently: true })!;
    const shots = [];
    for (const { data, at, receivedAt } of samples) {
      const img = new Image();
      img.src = `data:image/jpeg;base64,${data}`;
      await img.decode();
      const scaleX = img.width / window.innerWidth, scaleY = img.height / window.innerHeight;
      context.drawImage(img, (click.x - 60) * scaleX, (click.y - 60) * scaleY,
        120 * scaleX, 120 * scaleY, 0, 0, 30, 30);
      shots.push({ at, receivedAt, pixels: context.getImageData(0, 0, 30, 30).data });
    }
    const before = shots.filter(shot => shot.at < endedAt);
    const baseline = before.at(-1)?.pixels;
    if (!baseline || before.length < 3) throw new Error("Insufficient compositor frames before the edit");
    const scores = shots.map(({ at, receivedAt, pixels }) => {
      let changed = 0;
      for (let i = 0; i < pixels.length; i += 4) {
        const rgbDelta = Math.abs(pixels[i] - baseline[i]) + Math.abs(pixels[i + 1] - baseline[i + 1]) +
          Math.abs(pixels[i + 2] - baseline[i + 2]);
        if (rgbDelta > 24) changed++;
      }
      return { relativeMs: at - endedAt, receivedAfterMs: receivedAt - endedAt, changed };
    });
    const threshold = Math.max(6, Math.max(...scores.slice(0, before.length).map(score => score.changed)) + 5);
    const after = scores.slice(before.length);
    const first = after.findIndex(score => score.changed >= threshold);
    return { threshold, scores, framesToChange: first >= 0 ? first + 1 : null,
      frameTimestampMs: first >= 0 ? after[first].relativeMs : null,
      frameReceivedMs: first >= 0 ? after[first].receivedAfterMs : null };
  }, { frames, endedAt, click });
}
