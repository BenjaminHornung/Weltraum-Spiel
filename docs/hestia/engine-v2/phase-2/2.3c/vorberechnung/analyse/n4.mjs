import { readFileSync } from 'node:fs';
const j=JSON.parse(readFileSync(process.argv[2],'utf8')); const s=j.stepTimes;
for (let e=0;e<s.length;e++){ if(!(s[e].removedCells>0)) continue;
  const row=[]; for(let k=e;k<e+60&&k<s.length;k++){const r=s[k]; row.push(`${k-e}:${r.generationPending?'G':''}${r.connectivityPending?'C':''}${r.stabilityMs>0?'S':''}${r.releasedBodies>0?'R'+r.releasedBodies:''}${r.releaseQueueLength?'q'+r.releaseQueueLength:''} w${r.workUnits} a${r.activeBodies}`);}
  console.log('edit',s[e].step, row.join(' | ')); if (process.argv[3]==='1') break; }
