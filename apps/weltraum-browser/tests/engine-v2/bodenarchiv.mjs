import { readFile, readdir } from "node:fs/promises";
import path from "node:path";
import { parseArgs } from "node:util";
import { PNG } from "playwright-core/lib/utilsBundle";
import { groundLuminanceDifference } from "./bodenfarben.mjs";

const { values: { archive, reference } } = parseArgs({ options: {
  archive: { type: "string" }, reference: { type: "string" },
} });
if (!archive) throw Error("Aufruf: node bodenarchiv.mjs --archive <Messordner> [--reference <12463.png>]");
const masks = (await readdir(archive)).filter(name => name.endsWith("-maske.png"));
const referenceMask = "zielbild-12463-maske.png";
if (reference && !masks.includes(referenceMask)) throw Error(`Referenzmaske fehlt in ${archive}.`);
const entries = [];
for (const mask of masks) {
  const image = mask === referenceMask ? reference : path.join(archive, mask.replace(/-maske\.png$/, ".png"));
  if (!image) continue;
  const photo = PNG.sync.read(await readFile(image));
  const semantic = PNG.sync.read(await readFile(path.join(archive, mask)));
  if (photo.width !== semantic.width || photo.height !== semantic.height) throw Error(`Maskengröße passt nicht zu ${image}.`);
  const land = new Uint8Array(photo.width * photo.height);
  for (let i = 0; i < land.length; i++) {
    const r = semantic.data[i * 4], g = semantic.data[i * 4 + 1];
    land[i] = r > g ? 1 : g > r ? 2 : 0;
  }
  entries.push({ image: path.basename(image), groundTexture: groundLuminanceDifference(photo, land) });
}
if (!entries.length) throw Error(`Keine auswertbaren Masken in ${archive}.`);
console.log(JSON.stringify(entries, null, 2));
