import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const at = path => new URL(path, import.meta.url);
const phy01 = "../../handoff/hestia-other-pc-2026-10-13/ProducerSource/PHY-01/phy-01-rapier-followup/";
const vendor = "../../apps/weltraum-browser/vendor/rapier-phy01-positive-margin-r05/";
const r03 = phy01 + "revisions/positive-margin-safe-compile-closure-r03/";
const r05 = phy01 + "revisions/positive-margin-descriptor-package-r05/";
const profile = JSON.parse(readFileSync(at(vendor + "profile.json")));
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const hash = path => sha(readFileSync(at(path)));
const lf = bytes => Buffer.from(bytes.toString("utf8").replaceAll("\r\n", "\n"));

function files(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap(entry => {
    const path = join(dir, entry.name);
    return entry.isDirectory() ? files(path) : [path];
  });
}

// The archived build-native.mjs script hashes a JSON object with these two
// ordered arrays. Its provenance manifests are absent in this export. Use
// sorted local paths and record the result as a new inventory fingerprint.
const candidate = fileURLToPath(at(r03 + "candidate"));
const all = files(candidate).sort().map(absolute => ({
  path: relative(candidate, absolute).replaceAll("\\", "/"),
  sha256: sha(readFileSync(absolute)),
}));
const sourceDigests = all.filter(file => file.path.startsWith("source/"))
  .map(file => ({ ...file, path: file.path.slice("source/".length) }));
const dependencySourceDigests = all.filter(file => file.path.startsWith("parry3d/"));
const lock = r03 + "candidate/candidate-rust/Cargo.lock";
const base64 = /"([A-Za-z0-9+/=]+)"/.exec(readFileSync(at(vendor + "src/wasmBytes.ts"), "utf8"))[1];
const checks = {
  packageRevision: profile.packageRevision,
  upstreamRevisionInProfile: profile.upstreamRevision,
  expectedSourceDigest: profile.nativeSourceDigest,
  localCandidateFiles: all.length,
  sourceFileCounts: { rapier: sourceDigests.length, parry: dependencySourceDigests.length,
    wrapper: all.length - sourceDigests.length - dependencySourceDigests.length },
  localInventoryFingerprint: sha(JSON.stringify({ sourceDigests, dependencySourceDigests })),
  cargoLockRawSha256: hash(lock),
  cargoLockLfSha256: sha(lf(readFileSync(at(lock)))),
  expectedCargoLockSha256: profile.cargoLockSha256,
  activeProcessedWasmSha256: hash(vendor + "src/rapier_wasm3d_bg.wasm"),
  activeEmbeddedWasmSha256: sha(Buffer.from(base64, "base64")),
  r05CandidateProcessedWasmSha256: hash(r05 + "candidate/src/rapier_wasm3d_bg.wasm"),
  r05BindgenOutputSha256: hash(r05 + "outputs/bindgen-web-margin/rapier_wasm3d_bg.wasm"),
  archivedR03CargoWasmSha256: hash(r03 + "outputs/cargo-release/rapier_wasm3d.wasm"),
  rebuiltR03CargoWasmSha256: hash("target-r05/wasm32-unknown-unknown/release/rapier_wasm3d.wasm"),
  expectedCargoWasmSha256: profile.rawCargoWasmSha256,
};
assert.equal(checks.cargoLockLfSha256, checks.expectedCargoLockSha256);
assert.equal(checks.activeProcessedWasmSha256, profile.wasmSha256);
assert.equal(checks.activeEmbeddedWasmSha256, profile.wasmSha256);
assert.equal(checks.r05CandidateProcessedWasmSha256, profile.wasmSha256);
assert.equal(checks.r05BindgenOutputSha256, profile.wasmSha256);
assert.equal(checks.archivedR03CargoWasmSha256, checks.expectedCargoWasmSha256);
writeFileSync(at("r05-hashes.json"), JSON.stringify(checks, null, 2) + "\n");
console.log(JSON.stringify(checks, null, 2));
