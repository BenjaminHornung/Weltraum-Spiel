import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
const root=process.argv[2], want=process.argv[3]; const files=[];
(function walk(d){ for (const n of readdirSync(d)) { const p=join(d,n); if (statSync(p).isDirectory()) walk(p); else if (n==='browser.json'&&p.split(/[\\/]/).includes(want)) files.push(p);} })(root);
let rel=0, form=0, tr=0, col=0, n=0, ret=0, retCol=0, rn=0, bodies=0, physRel=[], physNo=[];
for (const f of files){ const j=JSON.parse(readFileSync(f,'utf8')); for(const run of j.runs){ for(const s of run.measurements.steps){const r=s.report; if(!r) continue;
 if (r.releasedBodies>0){ n++; rel+=r.releaseMs; form+=r.formationMs; tr+=r.rapierTransferMs; col+=r.releaseColliderMs; bodies+=r.releasedBodies; }
 if (r.returnedBodies>0){ rn++; ret+=r.returnMs; retCol+=r.returnColliderMs; }
}}}
console.log(want,'releaseSteps',n,'bodies/step',(bodies/n).toFixed(2),'release ms/step',(rel/n).toFixed(2),'formation',(form/n).toFixed(2),'transfer',(tr/n).toFixed(2),'of which terrain collider',(col/n).toFixed(2));
console.log(want,'returnSteps',rn,'return ms/step',(ret/rn).toFixed(2),'of which collider',(retCol/rn).toFixed(2));
