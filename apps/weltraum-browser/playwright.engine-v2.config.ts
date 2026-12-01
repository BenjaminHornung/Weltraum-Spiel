import { defineConfig } from "@playwright/test";

const port = Number(process.env.HESTIA_V2_PORT ?? 5188);

export default defineConfig({
  testDir: "./tests/engine-v2",
  workers: 1,
  retries: 0,
  timeout: process.env.HESTIA_V2_SERIES === "1" ? 360_000 : 75_000,
  outputDir: process.env.HESTIA_V2_CASE_DIR ?? "./evidence/playwright-output/engine-v2",
  reporter: "list",
  use: {
    baseURL: `http://127.0.0.1:${port}`,
    headless: false,
    viewport: { width: 1920, height: 1080 },
    deviceScaleFactor: 1,
    launchOptions: {
      executablePath: process.env.WELTRAUM_PLAYWRIGHT_EXECUTABLE_PATH
        ?? "C:/Program Files/Google/Chrome/Application/chrome.exe",
      args: ["--enable-webgpu-developer-features", "--window-size=2000,1200",
        ...(process.env.HESTIA_V2_DARK_COVER === "1" ? ["--force-dark-mode"] : []),
        ...(process.env.HESTIA_V2_GPU === "arc" ? [] : ["--force-high-performance-gpu"])],
      ignoreDefaultArgs: ["--enable-unsafe-swiftshader"],
      chromiumSandbox: true,
    },
  },
  webServer: {
    cwd: process.env.HESTIA_V2_PREVIEW_APP,
    command: `"${process.execPath}" ./node_modules/vite/bin/vite.js preview --config vite.build.config.mjs --configLoader native --host 127.0.0.1 --port ${port} --strictPort`,
    url: `http://127.0.0.1:${port}`,
    reuseExistingServer: false,
    timeout: 20_000,
  },
});
