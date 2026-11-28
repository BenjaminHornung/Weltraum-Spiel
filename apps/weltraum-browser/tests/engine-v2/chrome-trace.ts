import type { Browser } from "@playwright/test";
import { createWriteStream } from "node:fs";
import { pipeline } from "node:stream/promises";
import { createGzip } from "node:zlib";

export async function startChromeTrace(browser: Browser) {
  const cdp = await browser.newBrowserCDPSession();
  const completed = new Promise<string>((resolve, reject) => {
    cdp.once("Tracing.tracingComplete", event => {
      if (event.stream) resolve(event.stream);
      else reject(new Error("Chrome trace stream missing"));
    });
  });
  await cdp.send("Tracing.start", {
    transferMode: "ReturnAsStream",
    traceConfig: { recordMode: "recordAsMuchAsPossible", includedCategories: [
      "toplevel", "viz", "cc", "gpu", "blink", "blink.user_timing",
      "disabled-by-default-gpu.service", "disabled-by-default-viz.quads",
      "disabled-by-default-devtools.timeline.frame", "benchmark",
    ] },
  });
  return async (path: string) => {
    await cdp.send("Tracing.end");
    const handle = await completed;
    async function* chunks() {
      for (;;) {
        const result = await cdp.send("IO.read", { handle, size: 256 * 1024 });
        yield Buffer.from(result.data, result.base64Encoded ? "base64" : "utf8");
        if (result.eof) return;
      }
    }
    try {
      await pipeline(chunks(), createGzip(), createWriteStream(path));
    } finally {
      await cdp.send("IO.close", { handle });
      await cdp.detach();
    }
  };
}
