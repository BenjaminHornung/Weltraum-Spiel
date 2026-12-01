import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
const root = process.argv[2], want = process.argv[3], thr = Number(process.argv[4]??25);
const files = [];
(function walk(d){ for (const n of readdirSync(d)) { const p = join(d,n); if (statSync(p).isDirectory()) walk(p); else if (n==='browser.json' && p.includes(want)) files.push(p);} })(root);
const c = {}; let n=0; const sumBy={};
for (const f of files) { const j = JSON.parse(readFileSync(f,'utf8'));
  for (const run of j.runs) { const st = run.measurements.steps.map(s=>s.report).filter(Boolean);
    for (let i=0;i<st.length;i++){ const r=st[i]; if (r.totalMs<=thr) continue; n++;
      const p1=st[i-1]??{}, p2=st[i-2]??{};
      const k = r.releasedBodies>0 ? 'A release same step' : (p1.releasedBodies>0||p2.releasedBodies>0) ? 'B release in 2 prev steps' : (r.returnedBodies>0||p1.returnedBodies>0||p2.returnedBodies>0) ? 'C return in this/2 prev' : (r.impactBodyTransferMs>0||p1.impactBodyTransferMs>0) ? 'D body split' : (r.physicsSubsteps>1) ? 'E substeps>1' : 'F none (awake load)';
      c[k]=(c[k]??0)+1; (sumBy[k] ??= []).push(r.activeBodies);
    } } }
console.log(want, 'steps>',thr, n); for (const k of Object.keys(c).sort()) { const a=sumBy[k].sort((x,y)=>x-y); console.log(' ',k, c[k], (100*c[k]/n).toFixed(0)+'%', 'awake p50', a[a.length>>1]); }
