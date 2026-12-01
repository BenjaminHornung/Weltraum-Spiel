import { readFileSync } from 'node:fs';
const f = process.argv[2];
const j = JSON.parse(readFileSync(f, 'utf8'));
function shape(v, d=0) {
  if (Array.isArray(v)) return `[${v.length}] ` + (v.length ? shape(v[0], d+1) : '');
  if (v && typeof v === 'object') { if (d>3) return '{…}'; return '{' + Object.keys(v).map(k => k + ':' + shape(v[k], d+1)).join(', ') + '}'; }
  return typeof v;
}
console.log(shape(j).slice(0, 6000));
