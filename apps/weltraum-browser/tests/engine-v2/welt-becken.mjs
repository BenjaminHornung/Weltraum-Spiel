// Cross-section of the real native solver output. Each square is one 12.5 cm cell.
import { readFile,writeFile } from "node:fs/promises";
import assert from "node:assert/strict";
import path from "node:path";
const dir=process.argv[2];
const csv=await readFile(path.join(dir,"becken.csv"),"utf8");
const rows=csv.trim().split(/\r?\n/).slice(1).map(line=>{
  const [tick,work,pending,volume,net,section]=line.split(",");
  assert.equal(section.length,128);
  return {tick:+tick,work:+work,pending:+pending,volume:+volume,net:+net,
    masks:section.match(/.{4}/g).map(s=>parseInt(s,16))};
});
for(const r of rows) {
  assert.equal(r.volume-rows[0].volume,r.net);
  assert(r.work<=256);
}
const last=rows.at(-1);
const spill=r=>r.volume-last.volume;
const half=rows.find(r=>spill(r)*2<=spill(rows[0]));
const svg=['<svg xmlns="http://www.w3.org/2000/svg" width="1152" height="964" viewBox="0 0 1152 964">',
  '<rect width="1152" height="964" fill="#122637"/>',
  '<g font-family="Segoe UI, sans-serif" fill="#f1faf9"><text x="44" y="52" font-size="32" font-weight="600">Becken mit Wandöffnung</text>',
  '<text x="44" y="86" font-size="19">Schnitt bei z = 16 · Zellkante 12,5 cm · Oberkante der Schwelle bei 0,50 m</text>'];
for (const [j,r] of [rows[0],rows.find(r=>r.tick===60),half,last].entries()) {
  const y=128+j*207;
  svg.push('<g transform="translate(44 '+y+')"><text font-size="21">Schritt '+r.tick+'</text>',
    '<text font-size="16" y="30">'+(r.volume/16711680/512).toFixed(4)+' m³</text>',
    '<text font-size="16" y="56">'+r.pending+' offen</text>');
  for (const [x,mask] of r.masks.entries()) for(let h=0;h<12;h++){
    const wall=x<2 || (x===16 && (r.tick<60 || h<4 || h>=7));
    const fill=wall?"#d8b484":mask&(1<<h)?"#39c5ce":"#233f53";
    svg.push('<rect x="'+(270+14*x)+'" y="'+(11-h)*14+'" width="13" height="13" fill="'+fill+'"/>');
  }
  svg.push('</g>');
}
svg.push('</g></svg>');
await writeFile(path.join(dir,"becken.svg"),svg.join("\n"));
