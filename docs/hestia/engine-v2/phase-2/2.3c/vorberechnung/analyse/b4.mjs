import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
const root = process.argv[2];
const files = [];
(function walk(d){ for (const n of readdirSync(d)) { const p = join(d,n); if (statSync(p).isDirectory()) walk(p); else if (n==='browser.json') files.push(p);} })(root);
const P = ['generateMs','applyMs','stabilityMs','connectivityMs','formationMs','rapierTransferMs','returnMs','impactBodyPlanningMs','impactBodyTransferMs','physicsMs'];
const agg = {};
const thr = Number(process.argv[3] ?? 25);
for (const f of files) {
  const rel = f.split(/[\\/]/).slice(-4);
  const scene = rel[1].replace(/^(rtx|arc)-/,'').replace(/-uncapped.*/,'') ;
  const gpu = rel[1].slice(0,3);
  const key = scene;
  let j; try { j = JSON.parse(readFileSync(f,'utf8')); } catch { continue; }
  for (const run of j.runs ?? []) for (const s of run.measurements?.steps ?? []) {
    const r = s.report; if (!r || r.totalMs <= thr) continue;
    const a = agg[key] ??= { n:0, total:0, dom:{}, ph:Object.fromEntries(P.map(p=>[p,0])), other:0, sub:{}, act:[], maxStep:null, releaseCollider:0, returnCollider:0, work:[], newb:0, rel:0, ret:0 };
    a.n++; a.total += r.totalMs;
    let sum=0, best='other', bv=-1;
    for (const p of P) { a.ph[p]+=r[p]; sum+=r[p]; if (r[p]>bv){bv=r[p];best=p;} }
    const oth = r.totalMs - sum; a.other += oth; if (oth>bv) best='other';
    a.dom[best]=(a.dom[best]??0)+1;
    a.sub[r.physicsSubsteps]=(a.sub[r.physicsSubsteps]??0)+1;
    a.act.push(r.activeBodies);
    a.releaseCollider += r.releaseColliderMs; a.returnCollider += r.returnColliderMs;
    a.work.push(r.workUnits); a.newb += r.newBodies>0; a.rel += r.releasedBodies>0; a.ret += r.returnedBodies>0;
    if (!a.maxStep || r.totalMs > a.maxStep.totalMs) a.maxStep = {gpu, totalMs:r.totalMs, physicsMs:r.physicsMs, sub:r.physicsSubsteps, active:r.activeBodies, release:r.releaseMs, formation:r.formationMs, transfer:r.rapierTransferMs, relCol:r.releaseColliderMs, work:r.workUnits, newBodies:r.newBodies, stability:r.stabilityMs, conn:r.connectivityMs, ret:r.returnMs, imp:r.impactBodyPlanningMs+r.impactBodyTransferMs, step:r.step};
  }
}
for (const [k,a] of Object.entries(agg)) {
  const pct = Object.fromEntries(Object.entries(a.ph).map(([p,v])=>[p.replace('Ms',''), (100*v/a.total).toFixed(1)]).filter(([,v])=>v!=='0.0'));
  a.act.sort((x,y)=>x-y); a.work.sort((x,y)=>x-y);
  console.log(`\n## ${k}: steps>${thr}=${a.n} sumMs=${a.total.toFixed(0)} other%=${(100*a.other/a.total).toFixed(1)}`);
  console.log(' share%', JSON.stringify(pct), 'releaseCollider%', (100*a.releaseCollider/a.total).toFixed(1), 'returnCollider%', (100*a.returnCollider/a.total).toFixed(1));
  console.log(' dominant', JSON.stringify(a.dom), 'substeps', JSON.stringify(a.sub));
  console.log(' active median', a.act[a.act.length>>1], 'max', a.act.at(-1), 'work median', a.work[a.work.length>>1], 'stepsWithNewBodies', a.newb, 'withRelease', a.rel, 'withReturn', a.ret);
  console.log(' max', JSON.stringify(a.maxStep));
}
