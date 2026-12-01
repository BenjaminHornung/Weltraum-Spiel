import { readFileSync } from 'node:fs';
for (const f of process.argv.slice(2)) { const j=JSON.parse(readFileSync(f,'utf8')); const s=j.stepTimes;
  const runs=[]; let cur=null;
  for (const r of s){ const p=r.impactBodyPlanningMs>0; if(p){ if(!cur){cur={start:r.step,n:0,units:0,ms:0}; runs.push(cur);} cur.n++; cur.units+=r.workUnits; cur.ms+=r.impactBodyPlanningMs; cur.end=r.step;} else if (cur && r.impactBodyTransferMs>0){cur.transferStep=r.step; cur.frag=r.impactBodyFragments; cur=null;} else if(cur && r.step-cur.end>1){cur=null;} }
  console.log(f.split(/[\/]/).pop(), runs.filter(x=>x.n>2).slice(0,6).map(x=>JSON.stringify({start:x.start,planSteps:x.n,transfer:x.transferStep,units:x.units,ms:+x.ms.toFixed(1),frag:x.frag})).join(' '));
  // stability runs
  const st=[]; cur=null; for (const r of s){ if(r.stabilityMs>0){ if(!cur){cur={start:r.step,n:0,ms:0}; st.push(cur);} cur.n++; cur.ms+=r.stabilityMs; cur.end=r.step;} else cur=null; }
  console.log('   stability runs', st.slice(0,5).map(x=>`${x.start}+${x.n} (${x.ms.toFixed(1)}ms)`).join(', '));
}
