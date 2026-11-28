import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const target = process.argv[2] ?? "target";
const label = process.argv[3] ?? "final";
assert(/^target(?:-[\w-]+)?$/.test(target));
assert(/^[\w-]+$/.test(label));
const at = name => new URL(name, import.meta.url);
const exe = fileURLToPath(at(`${target}/release/hestia-v2-kern.exe`));
const result = spawnSync(exe, ["reference", fileURLToPath(at("reference-input.json"))], {
  encoding: "utf8", maxBuffer: 16 * 1024 * 1024,
});
if (result.error) throw result.error;
assert.equal(result.status, 0, result.stderr);
const actual = JSON.parse(result.stdout);
const expected = JSON.parse(readFileSync(at("reference-expected.json")));
assert.equal(actual.length, expected.length);
const mismatches = [];

const close = (actual, expected) => {
  assert(Math.abs(actual - expected) <= Math.max(1e-8, Math.abs(expected) * 1e-10),
    `mass property ${actual} differs from ${expected}`);
};
for (const [index, row] of actual.entries()) {
  const other = expected[index];
  const key = ({ id, trial, state }) => ({ id, trial, state });
  assert.deepEqual(key(row), key(other));
  try {
    assert.equal(row.status, other.status);
    assert.deepEqual(row.directRemoved, other.directRemoved);
    assert.equal(row.fragments.length, other.fragments.length, "fragment count");
    for (const [fragmentIndex, fragment] of row.fragments.entries()) {
      const { mass, ...geometry } = fragment;
      const { mass: expectedMass, ...expectedGeometry } = other.fragments[fragmentIndex];
      assert.deepEqual(geometry, expectedGeometry);
      close(mass.totalMassKg, expectedMass.totalMassKg);
      for (const quantity of ["center", "inertia"])
        mass[quantity].forEach((value, i) => close(value, expectedMass[quantity][i]));
    }
  } catch (error) {
    mismatches.push({ ...key(row), message: error.message.split("\n").slice(0, 8).join("\n") });
  }
}
writeFileSync(at(`reference-actual-${label}.json`), JSON.stringify(actual) + "\n");
const summary = { passed: actual.length - mismatches.length, total: actual.length, mismatches };
writeFileSync(at(`reference-comparison-${label}.json`), JSON.stringify(summary, null, 2) + "\n");
console.log(`${summary.passed}/${summary.total} Referenzzeilen stimmen`);
if (mismatches.length) process.exitCode = 1;
