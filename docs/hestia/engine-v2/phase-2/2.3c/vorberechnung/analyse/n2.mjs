import { readFileSync } from 'node:fs';
for (const f of process.argv.slice(2)) { const j=JSON.parse(readFileSync(f,'utf8')); const s=j.stepTimes;
 const name=f.split(/[\/]/).pop();
 const sum=(k)=>s.reduce((a,r)=>a+r[k],0);
 const steps=(k)=>s.filter(r=>r[k]>0).length;
 console.log(name,'initialCells',s[0].initialCells,'bodiesPeak',j.peakBodyCount,'activePeak',Math.max(...s.map(r=>r.activeBodies)),'stabilityReleased',j.stabilityReleasedCells,'fragCells',j.fragmentCellsTotal,
  '| sum ms: physics',sum('physicsMs').toFixed(0),'stability',sum('stabilityMs').toFixed(1),'conn',sum('connectivityMs').toFixed(1),'formation',sum('formationMs').toFixed(1),'transfer',sum('rapierTransferMs').toFixed(1),'relCol',sum('releaseColliderMs').toFixed(1),'return',sum('returnMs').toFixed(1),'retCol',sum('returnColliderMs').toFixed(1),'impPlan',sum('impactBodyPlanningMs').toFixed(1),'impTr',sum('impactBodyTransferMs').toFixed(1),'generate',sum('generateMs').toFixed(1),
  '| steps with: stability',steps('stabilityMs'),'conn',steps('connectivityMs'),'return',steps('returnMs'),'substeps>1',s.filter(r=>r.physicsSubsteps>1).length, 'meanSubsteps', (sum('physicsSubsteps')/s.length).toFixed(2), 'total', sum('totalMs').toFixed(0));
}
