import assert from "node:assert/strict";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { registerHooks } from "node:module";
import { fileURLToPath } from "node:url";

const root = new URL("../../", import.meta.url);
const app = new URL("apps/weltraum-browser/", root);
const evidence = new URL("docs/hestia/cloud/2026-11-22/cut-publication-review/evidence/component-oracle.json", root);
const historical = JSON.parse(readFileSync(evidence));

registerHooks({
  resolve(specifier, context, next) {
    if (!specifier.startsWith(".")) return next(specifier, context);
    const url = new URL(specifier, context.parentURL);
    for (const suffix of ["", ".ts", "/index.ts"]) {
      const href = url.href + suffix;
      const path = fileURLToPath(href);
      if (path.endsWith(".ts") && existsSync(path)) return next(href, context);
    }
    return next(specifier, context);
  },
});

const { createTerrainComponentIndex } = await import(new URL("src/voxel/structural/componentIndex/index.ts", app));
const { materializeCompactCells } = await import(new URL("src/voxel/structural/componentIndex/fragment.ts", app));
const { createHvpTerrainRoot } = await import(new URL("src/hestia-prototype/terrain/cutPlan.ts", app));
const { materializeHvpCoastSource, prepareHvpCoastSource } = await import(new URL("src/hvp/hvpCoastSource.ts", app));
const { cutAt, rootFor, diagonalFixture, uFixture } = await import(new URL("tests/unit/componentIndex/compactFixtures.ts", app));

const terrain = createHvpTerrainRoot(prepareHvpCoastSource(materializeHvpCoastSource()), "rockarm-scale", 1);
const cases = [
  { id: "rock-arm", cut: cutAt(terrain, [176, 78, 76], [180, 82, 80]) },
  { id: "mixed-u", cut: cutAt(rootFor(uFixture()), [12, 2, 4]) },
  ...[2, 6, 10].flatMap(last => [false, true].map(anchor => ({
    id: `diagonal-${last + 1}-blocks${anchor ? "-second-anchor" : ""}`,
    cut: cutAt(rootFor(diagonalFixture(last, anchor), [192, 32, 16]), [14, 2, 4]),
  }))),
];
assert.deepEqual(cases.map(entry => entry.id).sort(), historical.cases);

function input(id, { before, changed }) {
  const size = [before.sizeX, before.sizeY, before.sizeZ];
  const runs = [];
  for (let z = 0; z < size[2]; z++) {
    for (let y = 0; y < size[1]; y++) {
      for (let x = 0; x < size[0];) {
        const material = before.readSlot(x, y, z);
        assert(Number.isInteger(material));
        if (material === 0) { x++; continue; }
        let end = x + 1;
        while (end < size[0] && before.readSlot(end, y, z) === material) end++;
        runs.push({ start: [x, y, z], length: end - x, material_id: material });
        x = end;
      }
    }
  }
  return { id, size, runs, removed: changed.map(entry => entry.cell) };
}

function row(id, trial, state, index, cut) {
  const { status, fragments } = index.prepareCompact(cut);
  return {
    id, trial, state, status, directRemoved: cut.changed.map(entry => entry.cell),
    fragments: fragments.map(fragment => {
      const { mass } = fragment;
      const { x, y, z } = mass.centerOfMassMeters;
      return {
        cellCount: fragment.cellCount,
        members: materializeCompactCells(fragment).map(({x, y, z, materialId}) => ({cell: [x, y, z], materialId})),
        boxes: fragment.colliderBoxes,
        mass: {
          totalMassKg: mass.totalMassKg, center: [x, y, z],
          inertia: ["xx", "yy", "zz", "xy", "xz", "yz"].map(key => mass.inertiaTensorKgMetersSquared[key]),
        },
      };
    }),
  };
}

const expectations = [];
for (const { id, cut } of cases) {
  const blocks = [];
  const { sizeX, sizeY, sizeZ } = cut.before;
  for (let z = 0; z < Math.ceil(sizeZ / 16); z++)
    for (let y = 0; y < Math.ceil(sizeY / 16); y++)
      for (let x = 0; x < Math.ceil(sizeX / 16); x++) blocks.push([x, y, z]);

  for (let trial = 0; trial < 3; trial++) {
    const cold = createTerrainComponentIndex(cut.before);
    expectations.push(row(id, trial, "cold", cold, cut));
    cold.dispose();
    const streamed = createTerrainComponentIndex(cut.before, 4096);
    streamed.warm(blocks);
    for (const state of ["streamed", "repeated"]) expectations.push(row(id, trial, state, streamed, cut));
    streamed.dispose();
  }
}
assert.equal(expectations.length, historical.count);
for (const receipt of historical.work) {
  const row = expectations.find(entry => entry.id === receipt.id && entry.trial === receipt.trial && entry.state === receipt.state);
  assert.equal(row.directRemoved.length, receipt.directRemoved);
  assert.equal(row.fragments.length, receipt.fragments);
  assert.deepEqual(row.fragments.map(fragment => fragment.cellCount), receipt.cells);
  assert.deepEqual(row.fragments.map(fragment => fragment.boxes.length), receipt.shapes);
}
const write = (name, value) => writeFileSync(new URL(name, import.meta.url), JSON.stringify(value) + "\n");
write("reference-input.json", cases.map(({ id, cut }) => input(id, cut)));
write("reference-expected.json", expectations);
console.log(`${expectations.length} Referenzzeilen aus TypeScript erzeugt`);
