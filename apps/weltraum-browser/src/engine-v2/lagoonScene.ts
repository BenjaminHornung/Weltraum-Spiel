import { buildLandscape, lagoonLod } from "./lagoonLandscape";
import { lagoonHeight, lagoonWaterY } from "./lagoonTerrain";
import { lagoonPlants } from "./lagoonPlants";
import { lagoonSky } from "./lagoonSky";
import { createCanopyShade } from "./canopyShade";
import { lagoonAppearance } from "./biomeAppearance";
import type { View } from "./renderer";

export const plantBuffers: GPUVertexBufferLayout[] = [
  { arrayStride:16,attributes:[{shaderLocation:0,offset:0,format:"float32x4"}] },
  { arrayStride:24,stepMode:"instance",attributes:[{shaderLocation:1,offset:0,format:"float32x4"},
    {shaderLocation:2,offset:16,format:"float32x2"}] },
];

export function createLagoonScene(device:GPUDevice, seed:number) {
  const land=buildLandscape((x,z) => lagoonHeight(x,z,seed), lagoonWaterY-8);
  const plants=lagoonPlants(seed,land.surface);
  const sky=lagoonSky(device,seed,lagoonAppearance);
  const canopy=createCanopyShade(device,plants.groups,lagoonAppearance.sun);
  function vertexBuffer(label:string, data:Float32Array<ArrayBuffer>) {
    const buffer=device.createBuffer({label, size:data.byteLength,usage:GPUBufferUsage.VERTEX|GPUBufferUsage.COPY_DST});
    device.queue.writeBuffer(buffer,0,data);
    return buffer;
  }
  const chunks=Array.from(land.chunks.values(), chunk => ({
    x:chunk.x,z:chunk.z,count:chunk.faces.length/6, buffer:vertexBuffer("Lagoon terrace faces",new Float32Array(chunk.faces)),
  }));
  const groves=plants.groups.map(group => ({
    source: group.instances, visible: new Float32Array(group.instances.length),
    shape:vertexBuffer("Voxel plant template",group.vertices),
    sites:vertexBuffer("Lagoon plant sites",group.instances),
    count:group.instances.length/6,vertices:group.vertices.length/4,
  }));
  const geometryBytes=chunks.reduce((sum,c)=>sum+c.buffer.size,0);
  const plantBytes=groves.reduce((sum,g)=>sum+g.shape.size+g.sites.size,0);
  let lastView = "";
  function selectPlants(view: View, aspect: number) {
    const key = [...view.eye, ...view.forward, aspect].join(",");
    if (lastView === key) return;
    lastView = key;
    for (const grove of groves) {
      let end = 0;
      for (let i = 0; i < grove.source.length; i += 6) {
        const x = grove.source[i] - view.eye.x;
        const y = grove.source[i+1] - view.eye.y;
        const z = grove.source[i+2] - view.eye.z;
        const radius = 14*grove.source[i+3];
        const depth = x*view.forward.x + y*view.forward.y + z*view.forward.z;
        const side = x*view.right.x + z*view.right.z;
        const up = x*view.up.x + y*view.up.y + z*view.up.z;
        if (depth < -radius || Math.abs(side) > Math.max(0,depth)*view.tangent*aspect+2*radius ||
            Math.abs(up) > Math.max(0,depth)*view.tangent+2*radius) continue;
        grove.visible.set(grove.source.subarray(i, i+6), end);
        end += 6;
      }
      grove.count = end/6;
      if (end) device.queue.writeBuffer(grove.sites, 0, grove.visible, 0, end);
    }
  }
  return {
    sky, canopy, stats:{ plantCount:plants.count,templateCount:plants.templateCount,geometryBytes,plantBytes,
      lodMeters:lagoonLod,sightMeters:1000 },
    drawFar(pass:GPURenderPassEncoder,view:View,aspect:number) {
      for(const chunk of chunks) {
        const x=chunk.x-view.eye.x,z=chunk.z-view.eye.z;
        const depth=x*view.forward.x+z*view.forward.z;
        // Each horizontal chunk spans 128 m. Include the vertical range of the back ridge.
        if(depth < -192 || Math.abs(x*view.right.x+z*view.right.z)>Math.max(0,depth)*view.tangent*aspect+240 ||
          x*x+z*z>1140*1140) continue;
        pass.setVertexBuffer(0,chunk.buffer);
        pass.draw(6,chunk.count);
      }
    },
    drawPlants(pass:GPURenderPassEncoder,view:View,aspect:number) {
      selectPlants(view,aspect);
      for(const grove of groves) {
        if (!grove.count) continue;
        pass.setVertexBuffer(0,grove.shape);
        pass.setVertexBuffer(1,grove.sites);
        pass.draw(grove.vertices,grove.count);
      }
    },
  };
}
