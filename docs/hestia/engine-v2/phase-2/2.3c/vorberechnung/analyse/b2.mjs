import { readFileSync } from 'node:fs';
const j = JSON.parse(readFileSync(process.argv[2], 'utf8'));
const s = j.runs[0].measurements.steps;
console.log(JSON.stringify(s.find(x => (x.totalMs ?? x.ms ?? 0) > 25) ?? s[100]).slice(0, 4000));
