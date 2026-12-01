import { buildLandscape, lagoonLod } from "./lagoonLandscape";
import { terrainForProfile } from "./lagoonTerrain";
import { loadSitePlants } from "./sitePlants";
import { lagoonSky } from "./lagoonSky";
import { createCanopyShade } from "./canopyShade";
import { siteAppearance } from "./biomeAppearance";
import { siteProfile } from "./terrains/siteProfile";
import type { TerrainSite } from "./terrains/sites";
import { loadTerrainProfileAssets, terrainBounds, blockTerrainAtlas } from "./terrains/terrainProfile";
import type { View } from "./renderer";

export const plantBuffers: GPUVertexBufferLayout[] = [
  { arrayStride:16,attributes:[{shaderLocation:0,offset:0,format:"float32x4"}] },
  { arrayStride:24,stepMode:"instance",attributes:[{shaderLocation:1,offset:0,format:"float32x4"},
    {shaderLocation:2,offset:16,format:"float32x2"}] },
];

export async function createLandscapeScene(device:GPUDevice, site:TerrainSite, seed:number, trackPlantIds = false, reduced = false) {
  const appearance = siteAppearance(site);
  const profile = siteProfile(site);
  await loadTerrainProfileAssets(profile);
  const terrain = terrainForProfile(seed, profile);
  const land = buildLandscape(terrain, site.exteriorBaseMeters, terrainBounds(profile));
  const plants = await loadSitePlants(site.plants, site.groundcoverPalette.length, site.water?.levelMeters ?? -Infinity,
    seed, land.placementSurface, reduced, land.surface, terrain);
  const sky=lagoonSky(device,seed,appearance);
  const canopy=createCanopyShade(device,plants.groups,appearance.sun);
  function vertexBuffer(label:string, data:Float32Array<ArrayBuffer>) {
    const buffer=device.createBuffer({label, size:data.byteLength,usage:GPUBufferUsage.VERTEX|GPUBufferUsage.COPY_DST});
    device.queue.writeBuffer(buffer,0,data);
    return buffer;
  }
  const chunks=Array.from(land.chunks.values(), chunk => ({
    x:chunk.x,y:(chunk.minY+chunk.maxY)*.5,z:chunk.z,
    radius:Math.hypot(chunk.halfWidth,chunk.halfWidth,(chunk.maxY-chunk.minY)*.5),
    count:chunk.faces.length/6,buffer:vertexBuffer("Lagoon terrace faces",new Float32Array(chunk.faces)),
  }));
  // Frustum planes test the actual template envelope. A tree-sized margin on
  // every small herb would submit tens of thousands of invisible instances.
  function bounds(vertices:Float32Array) {
    let low=Infinity, high=-Infinity;
    for (let i=1;i<vertices.length;i+=4) {low=Math.min(low,vertices[i]);high=Math.max(high,vertices[i]);}
    const centerY=(low+high)*.5;
    let squared=0;
    for(let i=0;i<vertices.length;i+=4){
      const x=vertices[i], y=vertices[i+1]-centerY, z=vertices[i+2];
      squared=Math.max(squared,x*x+y*y+z*z);
    }
    return {centerY,radius:Math.sqrt(squared)};
  }
  const shapes = new Map<Float32Array, { shape: GPUBuffer; bounds: ReturnType<typeof bounds> }>();
  const groves = plants.groups.map(group => {
    let mesh = shapes.get(group.vertices);
    if (!mesh) {
      mesh = { shape: vertexBuffer("Voxel plant template", group.vertices), bounds: bounds(group.vertices) };
      shapes.set(group.vertices, mesh);
    }
    return { ...mesh, templateId: group.templateId, treeTemplate: group.treeTemplate,
      source: group.instances, visible: new Float32Array(group.instances.length),
      sourceSlots: trackPlantIds ? new Uint32Array(group.instances.length / 6) : undefined,
      sites: vertexBuffer("Lagoon plant sites", group.instances), count: group.instances.length / 6,
      vertices: group.vertices.length / 4 };
  });
  const geometryBytes=chunks.reduce((sum,c)=>sum+c.buffer.size,0);
  const plantBytes = [...shapes.values()].reduce((sum, mesh) => sum + mesh.shape.size, 0) +
    groves.reduce((sum, grove) => sum + grove.sites.size, 0);
  let lastView = "";
  function selectPlants(view: View, aspect: number) {
    const key = [...view.eye, ...view.forward, view.tangent, aspect].join(",");
    if (lastView === key) return;
    lastView = key;
    const horizontal=view.tangent*aspect;
    const horizontalNormal=Math.hypot(1,horizontal), verticalNormal=Math.hypot(1,view.tangent);
    for (const grove of groves) {
      let end = 0;
      for (let i = 0; i < grove.source.length; i += 6) {
        const x = grove.source[i] - view.eye.x;
        const scale=grove.source[i+3];
        const y = grove.source[i+1]+scale*grove.bounds.centerY-view.eye.y;
        const z = grove.source[i+2] - view.eye.z;
        const radius = scale*grove.bounds.radius;
        const depth = x*view.forward.x + y*view.forward.y + z*view.forward.z;
        const side = x*view.right.x + z*view.right.z;
        const up = x*view.up.x + y*view.up.y + z*view.up.z;
        if (depth+radius < 0 || Math.abs(side)>depth*horizontal+radius*horizontalNormal ||
            Math.abs(up)>depth*view.tangent+radius*verticalNormal) continue;
        grove.visible.set(grove.source.subarray(i, i+6), end);
        if (grove.sourceSlots) grove.sourceSlots[end / 6] = i / 6;
        end += 6;
      }
      grove.count = end/6;
      if (end) device.queue.writeBuffer(grove.sites, 0, grove.visible, 0, end);
    }
  }
  return {
    appearance, materialAtlas: blockTerrainAtlas(profile),
    // The probe replays this frame's compacted draw list with stable source IDs.
    probeGroves: () => groves,
    sky, canopy, stats:{ plantCount:plants.count,templateCount:plants.templateCount,geometryBytes,plantBytes,
      lodMeters:lagoonLod,sightMeters:1000 },
    // Shadow maps are built once, before the camera compacts the instance buffers.
    drawStaticOccluders(pass:GPURenderPassEncoder, plantsOnly:boolean) {
      if (plantsOnly) {
        for (const grove of groves) {
          pass.setVertexBuffer(0,grove.shape); pass.setVertexBuffer(1,grove.sites);
          pass.draw(grove.vertices,grove.source.length/6);
        }
      } else {
        for (const chunk of chunks) {pass.setVertexBuffer(0,chunk.buffer);pass.draw(6,chunk.count);}
      }
    },
    drawFar(pass:GPURenderPassEncoder,view:View,aspect:number) {
      const horizontal=view.tangent*aspect;
      const horizontalNormal=Math.hypot(1,horizontal), verticalNormal=Math.hypot(1,view.tangent);
      for(const chunk of chunks) {
        const x=chunk.x-view.eye.x,y=chunk.y-view.eye.y,z=chunk.z-view.eye.z;
        const depth=x*view.forward.x+y*view.forward.y+z*view.forward.z;
        const side=x*view.right.x+y*view.right.y+z*view.right.z;
        const up=x*view.up.x+y*view.up.y+z*view.up.z;
        if(depth+chunk.radius<0 || depth-chunk.radius>1121 || Math.abs(side)>depth*horizontal+chunk.radius*horizontalNormal ||
          Math.abs(up)>depth*view.tangent+chunk.radius*verticalNormal) continue;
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
