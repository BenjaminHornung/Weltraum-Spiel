import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { createServer } from "vite";
import { chromium } from "@playwright/test";

const [folder, target, query = "engineV2=lagune-zielbild&umwelt=0"] = process.argv.slice(2);
const host = JSON.parse(process.env.HESTIA_WELT_HOST);
const out = path.resolve(folder);
const url = new URLSearchParams(query);
url.set("measure","1");
url.set("simd","1");
url.set("kernThreads","6");
if(!url.has("qualitaet"))url.set("qualitaet","3");
url.set("landmaske","1");
await mkdir(out, { recursive:true });
const server = await createServer({ server: { host:"127.0.0.1", port:0, watch:null, hmr:false },
  cacheDir: "node_modules/.vite-welt-test", optimizeDeps: { noDiscovery:true, include:["three"] } });
let browser;
try {
  await server.listen();
  browser = await chromium.launch({ channel:"chrome", headless:false,
    args:["--enable-webgpu-developer-features","--force-high-performance-gpu","--start-maximized"] });
  for (const scale of [1,2]) {
    const page = await browser.newPage({ viewport:{width:1672,height:941}, deviceScaleFactor:scale });
    page.on("pageerror", e => console.error(e.message));
    await page.goto("http://127.0.0.1:"+server.httpServer.address().port+"/?"+url);
    await page.bringToFront();
    await page.waitForFunction(() => window.__engineV2?.fatal || window.__engineV2?.frames.length >= 130, null, {timeout:120000});
    if (url.get("umwelt") === "1") {
      await page.waitForFunction(() => window.__engineV2?.fatal || window.__engineV2?.umwelt?.length >= 601, null, {timeout:60000});
    }
    const until = Number(url.get("bildschritt") ?? 600);
    if(until>600) await page.waitForFunction(t=>window.__engineV2?.umwelt?.length>t,until,{timeout:60000});
    const result = await page.evaluate(until => {
      const {fatal, adapter, core, cameraPosition, frames, steps, umwelt} = window.__engineV2;
      const canvas = document.querySelector("canvas");
      const {quality,lagoon}=window.__engineV2;
      return {fatal, adapter, core, cameraPosition,quality,plantCount:lagoon?.plantCount,baseFaces:lagoon?.baseFaces,windFaces:lagoon?.windFaces,gpuBytes:lagoon?.gpuBytes,size:[canvas.width,canvas.height],
        visible:document.visibilityState, focused:document.hasFocus(), lastStep:steps.at(-1)?.report.step,
        samples:frames.slice(20,120).map(f=>f.gpu), umwelt:umwelt?.slice(0,until+1)};
    },until);
    assert(!result.fatal,result.fatal);
    assert.equal(result.visible,"visible");
    assert.equal(result.adapter.device.toLowerCase(),"0x744c");
    assert.match(result.adapter.description,/RX 7900 XTX/i);
    assert.equal(result.adapter.isFallbackAdapter,false);
    assert.deepEqual(result.size,[1672*scale,941*scale]);
    if (scale === 1) {
      const times = result.samples.map(g=>g?.frameMs).filter(Number.isFinite).sort((a,b)=>a-b);
      assert.equal(times.length,100);
      console.log(result.adapter.description,result.size,"p95",times[94],"max",times.at(-1),result.umwelt?.at(-1));
      if (url.get("umwelt") === "1") {
        assert.equal(result.umwelt.length,until+1);
        result.umwelt.forEach(({tick},i)=>assert.equal(tick,i));
      }
      await writeFile(path.join(out,"messung.json"),JSON.stringify({host,chrome:browser.version(),query:url.toString(),
        p95:times[94],max:times.at(-1), ...result},null,2));
    }
    await page.addStyleTag({content:".sprengplatz-controls {visibility:hidden}"});
    const photo=await page.screenshot({path:path.join(out,"bild-"+scale+".png")});
    if (scale === 1 && windowIsCoast(url)) {
      const metrics = await page.evaluate(async png => {
        const {decodePhoto, groundColors} = await import("/tests/engine-v2/bodenfarben.mjs");
        const {plantVisibility,gpuBytes} = window.__engineV2.lagoon;
        if (!plantVisibility?.complete || !plantVisibility.landMask) throw Error("Landmaske unvollständig");
        const {maskPng,...colors} = await groundColors(await decodePhoto(png),plantVisibility.landMask);
        return {gpuBytes,...colors};
      }, photo.toString("base64"));
      await writeFile(path.join(out,"boden.json"),JSON.stringify(metrics,null,2));
      console.log(metrics);
    }
    if (scale===2) {
      const board=await page.evaluate(async images=>{
        const board=document.createElement("canvas");
        board.width=2400;board.height=732;
        const c=board.getContext("2d");
        c.fillStyle="#101c27";c.fillRect(0,0,2400,732);
        c.fillStyle="white";c.font="24px system-ui";
        for (const [i,data] of images.entries()) {
          const image=new Image();
          image.src="data:image/png;base64,"+data;
          await image.decode();
          c.fillText(i?"Zielbild":"Hestia · Engine V2",i*1200+20,37);
          c.drawImage(image,1200*i,57,1200,675);
        }
        return board.toDataURL("image/jpeg",.94).split(",")[1];
      }, [photo.toString("base64"),(await readFile(target)).toString("base64")]);
      await writeFile(path.join(out,"tafel.jpg"),Buffer.from(board,"base64"));
    }
    await page.close();
  }
} finally {
  await browser?.close();
  await server.close();
}

function windowIsCoast(url) {
  return url.get("engineV2")?.startsWith("lagune");
}
