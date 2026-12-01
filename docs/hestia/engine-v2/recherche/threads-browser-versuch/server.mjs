// Static server with selectable isolation headers.
// modes: coopcoep (COOP same-origin + COEP require-corp), dip (Document-Isolation-Policy: isolate-and-credentialless only), none
import http from "node:http";
import { readFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
const root = path.dirname(fileURLToPath(import.meta.url));
const types = { ".html": "text/html", ".js": "text/javascript", ".mjs": "text/javascript", ".wasm": "application/wasm", ".json": "application/json" };
export function startServer(port, mode) {
  const server = http.createServer(async (req, res) => {
    try {
      const url = new URL(req.url, "http://x");
      let rel = decodeURIComponent(url.pathname);
      if (rel === "/") rel = "/web/index.html";
      const file = path.join(root, rel);
      if (!file.startsWith(root + path.sep) || !/^\/(web|out)\//.test(rel)) { res.writeHead(404).end("nf"); return; }
      const body = await readFile(file);
      const h = { "content-type": types[path.extname(file)] ?? "application/octet-stream", "cache-control": "no-store" };
      if (mode === "coopcoep") { h["cross-origin-opener-policy"] = "same-origin"; h["cross-origin-embedder-policy"] = "require-corp"; }
      if (mode === "dip") h["document-isolation-policy"] = "isolate-and-credentialless";
      // Same-origin only, but CORP is harmless and keeps worker/blob loads valid under COEP.
      if (mode !== "none") h["cross-origin-resource-policy"] = "same-origin";
      res.writeHead(200, h).end(body);
    } catch { res.writeHead(404).end("nf"); }
  });
  return new Promise((ok) => server.listen(port, "127.0.0.1", () => ok(server)));
}
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [port = "8080", mode = "coopcoep"] = process.argv.slice(2);
  await startServer(Number(port), mode);
  console.log(`http://127.0.0.1:${port}/ mode=${mode}`);
}
