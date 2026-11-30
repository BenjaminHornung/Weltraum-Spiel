import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
const root=process.argv[2], want=process.argv[3]; const files=[];
(function walk(d){ for (const n of readdirSync(d)) { const p=join(d,n); if (statSync(p).isDirectory()) walk(p); else if (n==='browser.json'&&p.split(/[\\/]/).includes(want)) files.push(p);} })(root);
const acc={gen:[0,0,0],stab:[0,0,0],conn:[0,0,0],rel:[0,0,0],ret:[0,0,0],imp:[0,0,0]};
for (const f of files){ const j=JSON.parse(readFileSync(f,'utf8')); for(const run of j.runs){ for(const s of run.measurements.steps){const r=s.report; if(!r) continue;
  const add=(k,ms,cond)=>{ if(cond){acc[k][0]+=ms; acc[k][1]+=r.workUnits; acc[k][2]++;} };
  add('gen', r.generateMs, r.generateMs>0 && r.stabilityMs===0 && r.connectivityMs===0 && r.releaseMs===0);
  add('stab', r.stabilityMs, r.stabilityMs>0 && r.generateMs===0 && r.connectivityMs===0 && r.releaseMs===0);
  add('conn', r.connectivityMs, r.connectivityMs>0 && r.generateMs===0 && r.stabilityMs===0 && r.releaseMs===0);
  add('rel', r.releaseMs, r.releaseMs>0 && r.generateMs===0 && r.connectivityMs===0 && r.stabilityMs===0 && r.returnMs===0);
  add('ret', r.returnMs, r.returnMs>0 && r.workUnits>0 && r.releaseMs===0 && r.generateMs===0 && r.connectivityMs===0);
  add('imp', r.impactBodyPlanningMs+r.impactBodyTransferMs, (r.impactBodyPlanningMs+r.impactBodyTransferMs)>0 && r.releaseMs===0 && r.generateMs===0 && r.connectivityMs===0 && r.stabilityMs===0);
}}}
for (const [k,[ms,u,n]] of Object.entries(acc)) console.log(want,k,'steps',n,'ms',ms.toFixed(1),'units',u,'µs/unit',n? (1000*ms/u).toFixed(3):'-', 'ms/step', n?(ms/n).toFixed(2):'-');
