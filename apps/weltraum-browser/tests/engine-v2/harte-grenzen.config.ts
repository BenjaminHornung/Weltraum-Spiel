import { defineConfig } from "@playwright/test";
import { fileURLToPath } from "node:url";
import base from "../../playwright.engine-v2.config";

const server = base.webServer;
if (!server || Array.isArray(server)) throw new Error("Expected product preview server");
const preview = process.env.HESTIA_LIMITS_PREVIEW_DIR;

export default defineConfig({
  ...base, testDir: ".", testMatch: "harte-grenzen.spec.ts", timeout: 240_000,
  webServer: {
    ...server, cwd: fileURLToPath(new URL("../../", import.meta.url)),
    command: preview ? server.command + ' --outDir "' + preview + '"' : server.command,
  },
});
