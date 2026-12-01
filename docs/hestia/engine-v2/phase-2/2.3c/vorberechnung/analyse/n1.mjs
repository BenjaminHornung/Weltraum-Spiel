import { readFileSync } from 'node:fs';
const thr = Number(process.argv[2]);
const P = ['generateMs','applyMs','stabilityMs','connectivityMs','formationMs','rapierTransferMs','returnMs','impactBodyPlanningMs','impactBodyTransferMs','physicsMs'];
for (const f of process.argv.slice(3)) {
  const j = JSON.parse(readFileSync(f,'utf8')); const st=j.stepTimes;
  let n=0,tot=0; const ph=Object.fromEntries(P.map(p=>[p,0])); const cls={}; let maxPh={};
  for (let i=0;i<st.length;i++){ const r=st[i]; for (const p of P) maxPh[p]=Math.max(maxPh[p]??0,r[p]);
    if (r.totalMs<=thr) continue; n++; tot+=r.totalMs; for (const p of P) ph[p]+=r[p];
    const p1=st[i-1]??{},p2=st[i-2]??{};
    const k = r.releasedBodies>0?'release':(p1.releasedBodies>0||p2.releasedBodies>0)?'afterRelease':(r.returnedBodies>0||p1.returnedBodies>0)?'return':(r.impactBodyTransferMs>0||p1.impactBodyTransferMs>0)?'split':r.physicsSubsteps>1?'substeps':'awake';
    cls[k]=(cls[k]??0)+1; }
  const name=f.split(/[\/]/).pop();
  console.log(name, 'n>'+thr, n, 'share%', JSON.stringify(Object.fromEntries(Object.entries(ph).filter(([,v])=>v>0).map(([p,v])=>[p.replace('Ms',''),(100*v/tot).toFixed(0)]))), JSON.stringify(cls));
  console.log('   max per phase', JSON.stringify(Object.fromEntries(Object.entries(maxPh).map(([p,v])=>[p.replace('Ms',''),v.toFixed(1)]))));
}
