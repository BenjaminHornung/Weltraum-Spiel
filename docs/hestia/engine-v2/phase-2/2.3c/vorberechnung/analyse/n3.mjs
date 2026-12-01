import { readFileSync } from 'node:fs';
const j=JSON.parse(readFileSync(process.argv[2],'utf8')); const s=j.stepTimes;
console.log('releaseWaveSteps',JSON.stringify(j.releaseWaveSteps),'first',j.firstReleaseWaveSteps,'budget',j.workBudgetMs, 'editStep', j.editStep);
// segment phases after each removal
let i=0; const out=[];
for (; i<s.length; i++) { if (s[i].removedCells>0) { const e=i; let g=e,c=e,q=e,first=null, nb=0, work=0, fragCells0=s[e].fragmentCellsTotal;
  for (let k=e;k<Math.min(s.length,e+400);k++){ const r=s[k]; work+=r.workUnits; if(r.generationPending) g=k; if(r.connectivityPending) c=k; if(r.releaseQueueLength>0) q=k; if(r.releasedBodies>0&&first===null) first=k; nb+=r.releasedBodies; if (k>e && r.removedCells>0) break; }
  out.push({edit:s[e].step, removed:s[e].removedCells, genDone:g-e+1, connDone:c-e+1, firstBody: first===null?null:first-e, queueEmpty:q-e+1, bodies:nb}); } }
console.log(out.map(o=>JSON.stringify(o)).join('\n'));
