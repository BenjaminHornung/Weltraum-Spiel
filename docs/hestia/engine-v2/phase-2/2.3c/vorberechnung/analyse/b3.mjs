import { readFileSync } from 'node:fs';
const j = JSON.parse(readFileSync(process.argv[2], 'utf8'));
console.log('status', j.status, 'invalid', String(j.invalid).slice(0,400));
const by = {};
for (const c of j.cases) { const k = c.label; by[k] ??= []; by[k].push([c.repeat, c.result?.above25, c.result?.longestMs, c.result?.timeScaleMin?.toFixed?.(2), c.result ? 'ok':'noresult']); }
for (const [k,v] of Object.entries(by)) console.log(k, JSON.stringify(v));
