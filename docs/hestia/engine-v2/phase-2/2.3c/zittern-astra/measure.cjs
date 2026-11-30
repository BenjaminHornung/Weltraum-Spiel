const fs = require('node:fs');
const path = require('node:path');
const http = require('node:http');
const app = path.resolve(__dirname, '../.worktrees/hestia-engine-v2-phase-2-3c/apps/weltraum-browser');
const { chromium } = require(path.join(app,'node_modules/playwright'));
const dist = path.join(app,'dist');
const server = http.createServer((req,res)=>{
  const name = new URL(req.url,'http://localhost').pathname;
  const file = path.resolve(dist,'.'+(name==='/'?'/index.html':name));
  if(!file.startsWith(dist+path.sep)||!fs.statSync(file,{throwIfNoEntry:false})?.isFile()){res.writeHead(404).end();return;}
  res.setHeader('Content-Type',({'.js':'application/javascript','.wasm':'application/wasm','.html':'text/html','.css':'text/css'})[path.extname(file)]||'application/octet-stream');
  fs.createReadStream(file).pipe(res);
});
(async()=>{
 await new Promise(ok=>server.listen(0,'127.0.0.1',ok));
 let browser;
 try {
 browser=await chromium.launch({executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:false,chromiumSandbox:true,args:['--enable-webgpu-developer-features','--force-high-performance-gpu','--window-size=1440,900'],ignoreDefaultArgs:['--enable-unsafe-swiftshader']});
 const results=[];
 const fixed=process.argv.includes('--fixed');
 for(const scene of ['einsturz&bauwerk=haus','sprengplatz']) for(const mode of fixed?['fixed']:['full','no-rays-or-dirty-history','no-dirty-history',...(scene.startsWith('einsturz')?['no-terrain','repeat','standard']:[])]) {
 const page=await browser.newPage({viewport:{width:1280,height:720},deviceScaleFactor:1});
 await page.addInitScript(mode=>{
 window.__engineV2Diagnostic={lightProfile:mode.startsWith('no-')?mode:undefined};
 if(mode==='fixed'){
 const write=GPUQueue.prototype.writeBuffer;
 GPUQueue.prototype.writeBuffer=function(buffer,offset,data,...rest){
 if(data instanceof Float32Array && data.length===28 && buffer.size===112 && (buffer.usage & GPUBufferUsage.UNIFORM)){
 data=data.slice();data[24]=0;window.phaseWrites=(window.phaseWrites||0)+1;
 }
 return write.call(this,buffer,offset,data,...rest);
 };
 }
 window.Worker=class extends Worker{constructor(...args){super(...args);window.probeWorker=this;}};
 const raf=window.requestAnimationFrame.bind(window);
 let frames=[], ids=[], baseStep;
 window.requestAnimationFrame=cb=>raf(t=>{
 const m=window.__engineV2, prev=m?.frames.length;cb(t);
 if(!m||m.frames.length===prev||m.frames.length<80||window.result)return;
 if(!window.observing){window.probeWorker.postMessage({type:'observe-rest'});window.observing=true;}
 if(!m.steps.at(-1)?.report.restPoseDelta)return;
 if(!frames.length) baseStep=m.steps.length;
 const c=document.querySelector('canvas'), ctx=new OffscreenCanvas(c.width,c.height).getContext('2d',{willReadFrequently:true});
 ctx.drawImage(c,0,0);frames.push(ctx.getImageData(0,0,c.width,c.height).data);ids.push(m.frames.at(-1).frame);
 if(frames.length<5)return;
 const stats=frames.slice(1).map(b=>{
 let any=0,over10=0,max=0, bands=[0,0,0,0],box=[c.width,c.height,-1,-1];
 for(let i=0;i<b.length;i+=4){
 let d=Math.max(...[0,1,2].map(j=>Math.abs(b[i+j]-frames[0][i+j])));
 if(d){any++;max=Math.max(max,d);}
 if(d>10){over10++;let x=(i/4)%c.width,y=Math.floor(i/4/c.width);bands[Math.floor(y*4/c.height)]++;box=[Math.min(box[0],x),Math.min(box[1],y),Math.max(box[2],x),Math.max(box[3],y)];}
 }
 return {any,over10,max,bands,box:over10?box:null};
 });
 const steps=m.steps.slice(baseStep-1);window.result={ids,size:[c.width,c.height],colors:new Set(new Uint32Array(frames[0].buffer)).size,adapter:m.adapter,stats,repeats:m.repeatedPresents?.length??0,steps:steps.map(s=>({step:s.report.step,pose:s.report.restPoseDelta,blocks:s.changes.blocks,changed:s.report.changedTerrainBlocks,suppressed:s.report.unchangedDirtyBlocksSuppressed,moving:s.report.movingBodies,particles:s.changes.particles}))};
 });
 },mode);
 await page.goto('http://127.0.0.1:'+server.address().port+'/?measure=1&engineV2='+scene+(['repeat','standard'].includes(mode)?'&fps=20&present='+mode:''));
 await page.waitForFunction(()=>window.result||window.__engineV2?.fatal,null,{timeout:30000});
 const r=await page.evaluate(()=>window.result||window.__engineV2.fatal);
 if(!r.ids||r.ids.some((n,i)=>n!==r.ids[0]+i)||r.colors<100)throw Error('invalid readback '+JSON.stringify(r));
 const phaseWrites=await page.evaluate(()=>window.phaseWrites);
 if(fixed && !(phaseWrites>=r.ids.at(-1))) throw Error('Missing frame uniform writes');
 results.push({scene,mode,phaseWrites,...r}); fs.writeFileSync(path.join(__dirname,fixed?'fixed.json':'results.json'),JSON.stringify(results,null,2));
 console.log(scene,mode,r.stats.map(v=>v.any)); await page.close();
 }
 }finally{await browser?.close();server.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
