import { defineConfig } from "@playwright/test";
import { fileURLToPath } from "node:url";
import base from "../../playwright.engine-v2.config";

if (process.env.HESTIA_V2_SERIES === "1") throw new Error("Present diagnosis requires a function smoke");
const webServer = base.webServer;
if (!webServer || Array.isArray(webServer)) throw new Error("Expected a single preview server");
const launch = base.use?.launchOptions;

export default defineConfig({
  ...base,
  testDir: fileURLToPath(new URL(".", import.meta.url)),
  webServer: { ...webServer, cwd: fileURLToPath(new URL("../../", import.meta.url)) },
  use: {
    ...base.use,
    launchOptions: {
      ...launch,
      args: [...(launch?.args ?? []),
        ...(process.env.HESTIA_V2_PAUSE_VARIANT === "direct-off" ? ["--disable-direct-composition"] : [])],
    },
  },
});
