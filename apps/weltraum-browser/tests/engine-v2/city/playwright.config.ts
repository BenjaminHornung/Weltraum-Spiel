import { defineConfig } from "@playwright/test";
import { fileURLToPath } from "node:url";
import base from "../../../playwright.engine-v2.config";

const launch = base.use?.launchOptions;
const server = base.webServer;
if (!server || Array.isArray(server)) throw new Error("Expected product preview server");
export default defineConfig({
  ...base, testDir:".", testMatch:["stadtblock.spec.ts","shadows.spec.ts","stadtfaelle.spec.ts"],
  webServer:{...server,cwd:fileURLToPath(new URL("../../../",import.meta.url)),
    command:process.env.HESTIA_CITY_DEV==="1"
      ? server.command.replace("preview --config vite.build.config.mjs","--config vite.config.ts")
      : process.env.HESTIA_CITY_PREVIEW_DIR
      ? server.command + ' --outDir "' + process.env.HESTIA_CITY_PREVIEW_DIR + '"'
      : server.command},
  use:{...base.use,launchOptions:{...launch,ignoreDefaultArgs:[
    ...(Array.isArray(launch?.ignoreDefaultArgs)?launch.ignoreDefaultArgs:[]),
    "--disable-back-forward-cache",
  ]}},
});
