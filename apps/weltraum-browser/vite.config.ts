import { defineConfig } from "vitest/config";

const isolationHeaders = { "Document-Isolation-Policy": "isolate-and-credentialless" };

export default defineConfig({
  server: {
    headers: isolationHeaders,
    host: "127.0.0.1",
    port: 5173,
    watch: {
      ignored: ["**/evidence/**", "**/dist/**"]
    }
  },
  preview: { headers: isolationHeaders },
  build: {
    target: "es2022",
    outDir: "dist",
    sourcemap: true
  },
  test: {
    include: ["tests/unit/**/*.test.ts"],
    environment: "node",
    maxWorkers: 1
  }
});
