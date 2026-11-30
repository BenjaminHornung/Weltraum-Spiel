import { readFileSync } from 'node:fs';
const j = JSON.parse(readFileSync(process.argv[2], 'utf8'));
const c = j.cases.find(c => c.result && c.result.above25 > 0) ;
const r = c.result;
console.log(c.kind, c.label, c.gpu);
console.log('worst60', JSON.stringify(r.worst60).slice(0,1500));
console.log('second0', JSON.stringify(r.seconds[0]).slice(0,2500));
console.log('during', JSON.stringify(r.duringCollapse).slice(0,800));
console.log('rest', JSON.stringify(r.rest).slice(0,800));
