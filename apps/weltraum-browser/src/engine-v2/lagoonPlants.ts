import { lagoonWaterY } from "./lagoonTerrain";
import type { LagoonPlantModel, LagoonPlantShape } from "./lagoonPlantModels";
import plantModels from "./lagoon-plant-models.json";

export function lagoonRandom(seed: number) {
  let state = seed >>> 0;
  return () => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return state / 4294967296;
  };
}

const speciesCount = 8;
export const plantPitch = 1 / 32;
const boxTriangles = [0, 1, 2, 2, 1, 3];

interface TreeModel { id: LagoonPlantModel; canopy: { height: number; radius: number } }

function v41Tree(id: LagoonPlantModel): TreeModel {
  const model = plantModels.models[id];
  if (!("canopy" in model)) throw Error(`Missing canopy bounds for ${id}`);
  return { id, canopy: model.canopy };
}

const treeForms: readonly { mature: readonly TreeModel[]; young: TreeModel }[] = [
  { mature: [{ id: "P01_v02", canopy: { height: 7.4, radius: 3.6 } }], young: v41Tree("P01_v04") },
  { mature: [{ id: "P02_v03", canopy: { height: 7.7, radius: 3.6 } }], young: v41Tree("P02_v04") },
  { mature: [{ id: "P03_v02", canopy: { height: 6.3, radius: 2.7 } }], young: v41Tree("P03_v04") },
  { mature: [v41Tree("P16_v06"), v41Tree("P16_v07")], young: v41Tree("P16_v08") },
  { mature: [{ id: "P18_v01", canopy: { height: 6.4, radius: 3.4 } }], young: v41Tree("P18_v04") },
  { mature: [{ id: "P19_v01", canopy: { height: 6.5, radius: 3.2 } }], young: v41Tree("P19_v04") },
];
const treeModels = treeForms.flatMap(({ mature, young }) => [...mature, young]);

const accentModels = new Map<number, { id: LagoonPlantModel; scale: number }>([
  [2, { id: "P10_v01", scale: .30 }],
  [3, { id: "P09_v01", scale: .24 }],
  [5, { id: "P12_v01", scale: .46 }],
]);

interface PlantGroup {
  treeTemplate?: LagoonPlantModel;
  canopy?: { height: number; radius: number };
  vertices: Float32Array<ArrayBuffer>;
  instances: Float32Array<ArrayBuffer>;
}

function treeAt(seed: number, x: number, z: number, aboveWater: number) {
  let hash = seed ^ Math.imul(Math.floor(x * 16), 0x27d4eb2d) ^ Math.imul(Math.floor(z * 16), 0x165667b1);
  hash = Math.imul(hash ^ (hash >>> 15), 0x85ebca6b);
  const roll = ((hash ^ (hash >>> 13)) >>> 0) % 100;
  // Stilt roots and hanging foliage favour the banks. Leaning coastal crowns
  // occur more often on open high ground. Umbrella and tiered trees dominate.
  const weights = aboveWater < 5 ? [31, 48, 64, 72, 82, 100]
    : aboveWater > 11 ? [26, 54, 62, 80, 92, 100] : [29, 52, 64, 76, 88, 100];
  return weights.findIndex(limit => roll < limit);
}

// All cuboid corners are snapped to the template's independent 3.125 cm grid.
function plantTemplate(species: number, detail: number, reduced: boolean) {
  const vertices: number[] = [];
  const random = lagoonRandom(1141 + species * 531);
  function box(x: number, y: number, z: number, w: number, h: number, d: number, color: number) {
    const lo = [x-w/2, y, z-d/2].map(v => Math.round(v/plantPitch)*plantPitch);
    const hi = [x+w/2, y+h, z+d/2].map((v,i) => Math.max(lo[i]+plantPitch, Math.round(v/plantPitch)*plantPitch));
    for (let axis = 0; axis < 3; axis++) {
      const u = (axis+1)%3, v = (axis+2)%3;
      for (let side = 0; side < 2; side++) {
        for (let i = 0; i < 6; i++) {
          const corner = boxTriangles[side ? i : 5-i];
          const p = [...lo];
          p[axis] = side ? hi[axis] : lo[axis];
          p[u] = corner & 1 ? hi[u] : lo[u];
          p[v] = corner & 2 ? hi[v] : lo[v];
          vertices.push(...p, (axis*2 + side) + color * 8);
        }
      }
    }
  }
  function wood(x0: number, y0: number, z0: number, x1: number, y1: number, z1: number, base: number, tip: number) {
    const steps = detail === 0 ? 5 : detail === 1 ? 3 : 1;
    for (let i = 0; i < steps; i++) {
      const t = (i + .5) / steps;
      const width = base + (tip - base) * t;
      box(x0 + (x1-x0) * t, y0 + (y1-y0) * i/steps, z0 + (z1-z0) * t,
        width + Math.abs(x1-x0)/steps, (y1-y0)/steps + plantPitch, width + Math.abs(z1-z0)/steps,
        i % 4 === 2 ? 1 : 0);
    }
  }
  if (species >= speciesCount) {
    // Low herbs share a small, voxel-snapped clump mesh. Individual stems
    // remain separate plants in the placement map at every detail level.
    const bush = species === speciesCount + 1;
    const material = bush ? 3 : species === speciesCount + 2 ? 5 : 11;
    if (reduced && detail > 0) {
      // Two crossed, double-sided leaf clusters retain the footprint of a distant
      // herb on Intel. Near plants and tree canopies keep their voxel geometry.
      const width=bush ? .48 : .36, height=bush ? .61 : .39;
      for (let axis=0;axis<2;axis++) {
        const corners=[[-width*.60,0],[width*.42,.1],[width*.70,height*.74],[-width*.25,height]];
        const indices = detail === 2 ? [0,1,2] : [0,1,2,0,2,3];
        for(let side=0;side<2;side++) for(const index of indices) {
          const [x,y]=corners[side ? (detail === 2 ? 2 : 3)-index : index];
          const snap=(v:number)=>Math.round(v/plantPitch)*plantPitch;
          // Lean both cards so their crowns also cover texels in the overhead AO map.
          const rise = Math.round(y/(2*plantPitch))*2*plantPitch;
          const face = axis===0 ? 5-side : side;
          vertices.push(axis===0?snap(x):-.5*rise,rise,axis===1?snap(x):.5*rise,
            material*8+face+.5);
        }
      }
      return new Float32Array(vertices);
    }
    const stems = detail === 0 ? 5 : detail === 1 ? 3 : 2;
    for (let i=0;i<stems;i++) {
      const angle=i*2.399;
      const x=Math.cos(angle), z=Math.sin(angle);
      const length=(bush ? .48 : .32)*(.6+.4*random());
      const width=bush ? .19 : .085;
      box(x*length*.31,0,z*length*.31,width+Math.abs(x)*length*.48,
        length*.63,width+Math.abs(z)*length*.48,material);
      box(x*length*.67,length*.55,z*length*.67,width+Math.abs(x)*length*.34,
        length*(bush ? .60 : .28),width+Math.abs(z)*length*.34,material+1);
    }
  } else if (species === 7) {
    // Woody understory fills the space between flat groundcover and tree crowns.
    const shoots = detail === 0 ? 6 : 3;
    for (let i = 0; i < shoots; i++) {
      const angle = i*2.399 + random()*.3;
      const reach = .22 + .57*random();
      const x = Math.cos(angle)*reach, z = Math.sin(angle)*reach;
      const height = .38 + .59*random();
      wood(0,0,0,x,height,z,.14,.07);
      const width = .38 + .43*random();
      box(x,height-.18,z,width,.32,width*.84,3);
      box(x+.06,height+.09,z,width*.76,.17,width*.64,4);
    }
  } else {
    const leaves = detail === 0 ? 9 : 4;
    for (let i=0; i<leaves; i++) {
      const a = i*2.399 + .17*random();
      const dx = Math.cos(a), dz = Math.sin(a);
      const length = .28+.53*random();
      const c = species===4 ? 11 : 5;
      const segments = detail === 0 ? 5 : 2;
      for(let s=0;s<segments;s++) {
        const t=(s+.5)/segments;
        const height = (species===6?.19:.39)*length*Math.sin(t*2.5);
        const width = .055 + (species===5?.10:.13)*(1-t);
        box(dx*t*length,height,dz*t*length,width+Math.abs(dx)*length/segments,.087,
          width+Math.abs(dz)*length/segments,t>.50 ? c+1 : c);
        if(detail===0 && species===4 && s>0 && s<4) {
          for(const sign of [-1,1]) box(dx*t*length+sign*dz*width,height+.045,
            dz*t*length-sign*dx*width,.13,.048,.14,c+1);
        }
      }
    }
  }
  return new Float32Array(vertices);
}

export function lagoonPlants(seed: number, surface: (x: number,z: number)=>number, shape: LagoonPlantShape,
    reduced = false) {
  const random = lagoonRandom(seed ^ 0x364fa81);
  const totalSpecies = speciesCount + 3;
  const groups = Array.from({length:totalSpecies*3}, () => [] as number[]);
  const treeSites = new Map<string, {x:number;z:number}[]>();
  let count = 0;
  function plant(x:number,z:number,species:number,scale:number) {
    const y=surface(x,z);
    if(y<lagoonWaterY+(species >= speciesCount ? .28 : .48)) return false;
    const distance=Math.hypot(x-32,z-32);
    // Small ground plants reach subpixel leaf detail much earlier than a tree canopy.
    const detailDistance = distance / (species < 2 ? 1 : .42 * scale);
    const detail=detailDistance<(reduced && species>=speciesCount ? 30 : 88) ? 0
      : detailDistance<(reduced && species>=speciesCount ? 95 : 230) ? 1 : 2;
    if(species<2) {
      const gx=Math.floor(x/7), gz=Math.floor(z/7);
      for(let iz=gz-1;iz<=gz+1;iz++) for(let ix=gx-1;ix<=gx+1;ix++) {
        if(treeSites.get(ix+","+iz)?.some(site=>Math.hypot(site.x-x,site.z-z)<5.8)) return false;
      }
      const key=gx+","+gz;
      const sites=treeSites.get(key)??[];
      sites.push({x,z});
      treeSites.set(key,sites);
    }
    const angle = random()*Math.PI*2;
    groups[species*3+detail].push(x,y-.06*scale,z,scale,Math.cos(angle),Math.sin(angle));
    count++;
    return true;
  }
  for(let attempt=0;count<5600 && attempt<160000;attempt++) {
    const near=count<1800, mid=count<3450;
    const a=random()*Math.PI*2, r=Math.sqrt(random())*(near?104:mid?268:980);
    const x=32+Math.cos(a)*r, z=32+Math.sin(a)*r;
    const y=surface(x,z), above=y-lagoonWaterY;
    if(above<.58) continue;
    const ledge=Math.max(Math.abs(surface(x+1.2,z)-y),Math.abs(surface(x,z+1.2)-y));
    if(above>2 && ledge<1.8 && random()<(near?.26:mid?.47:.85)) {
      if (plant(x,z,Number(random()<.34),(.72+.63*random())*(near?1:1.3)) && near) {
        // Understory grows in colonies at the edge of a canopy, leaving the beach open.
        const colony = 2 + Math.floor(random()*5);
        for (let j=0; j<colony && count<5600; j++) {
          const angle = random()*Math.PI*2, radius = 1.4+2.9*random();
          const px=x+Math.cos(angle)*radius, pz=z+Math.sin(angle)*radius;
          if (surface(px,pz)>lagoonWaterY+1.4) plant(px,pz,random()<.52 ? 7 : 4,.78+.64*random());
        }
      }
      continue;
    }
    if(above<1.35 && random()<.83) continue;
    const dominant=ledge>.36 ? (random()<.55?7:5) : above<2.5 ? 3 : 6;
    const patch=near ? 7+Math.floor(13*random()) : 3+Math.floor(5*random());
    const reach=1.4+1.8*random();
    for(let j=0; j<patch && count<5600; j++) {
      const phi=random()*Math.PI*2, radius=reach*Math.sqrt(random());
      const px=x+Math.cos(phi)*radius,pz=z+Math.sin(phi)*radius;
      if(Math.abs(surface(px,pz)-y)>1.8 || surface(px,pz)<lagoonWaterY+.54) continue;
      const chance=random();
      const species=chance<.68 ? dominant : chance<.80 && above>1.4 ? 2 : chance<.92 ? 4 : 3;
      const scale=(.36+1.19*random())*(1-.26*radius/reach);
      plant(px,pz,species,scale);
    }
  }
  // Branch from existing colonies and tree sites. Clear sand and the gaps
  // between colonies remain open; on steep sides only terrace tops take root.
  const occupied = new Set<number>();
  for (let group=0;group<speciesCount*3;group++) {
    const anchors=groups[group];
    const underTree=group<6;
    for (let i=0;i<anchors.length;i+=6) {
      const x=anchors[i], z=anchors[i+2];
      const local=Math.hypot(x-32,z-32)<190;
      const shoots=local ? (underTree ? 95 : 62) : (underTree ? 30 : 15);
      const reach=underTree ? 4.6*anchors[i+3] : 2.4+3.2*random();
      const colonySpecies=speciesCount+(underTree ? 1 : random()<.32 ? 2 : 0);
      for (let j=0;j<shoots;j++) {
        const angle=random()*Math.PI*2, radius=reach*Math.sqrt(random());
        const px=x+Math.cos(angle)*radius, pz=z+Math.sin(angle)*radius;
        const y=surface(px,pz);
        if(y<lagoonWaterY+.65 || Math.abs(y-surface(px+.14,pz))>.26 ||
            Math.abs(y-surface(px,pz+.14))>.26) continue;
        const key=(Math.floor(px*5)+8192)*16384+Math.floor(pz*5)+8192;
        if(occupied.has(key)) continue;
        occupied.add(key);
        const size=(.65+random()*.95)*(1-.22*radius/reach);
        plant(px,pz,colonySpecies,size);
      }
    }
  }
  // On newly exposed benches, runners establish colonies between the existing plants.
  const terraceRandom = lagoonRandom(seed ^ 0x317ac09);
  const colonySpacing = 1.65;
  for (let z = -118; z <= 182; z += colonySpacing) {
    for (let x = -118; x <= 182; x += colonySpacing) {
      const cx = x + terraceRandom() * colonySpacing, cz = z + terraceRandom() * colonySpacing;
      const height = surface(cx, cz);
      if (height < lagoonWaterY + .38 || Math.hypot(cx - 32, cz - 32) > 150) continue;
      const edge = Math.max(Math.abs(height - surface(cx + 2.4, cz)), Math.abs(height - surface(cx, cz - 2.4)));
      if (terraceRandom() > (edge > .3 ? .95 : height < lagoonWaterY + .65 ? .38 : .76)) continue;
      const species = speciesCount + Math.floor(3 * terraceRandom());
      const radius = 1.6 + 1.4 * terraceRandom();
      for (let shoot = 0; shoot < 108; shoot++) {
        const phi = terraceRandom() * 2 * Math.PI, r = Math.sqrt(terraceRandom()) * radius;
        const px = cx + Math.cos(phi) * r, pz = cz + Math.sin(phi) * r, y = surface(px, pz);
        if (y < lagoonWaterY + .32 || Math.abs(y - height) > 1.5 || Math.abs(y - surface(px + .16, pz - .16)) > .25) continue;
        const key = (Math.floor(px * 5) + 8192) * 16384 + Math.floor(pz * 5) + 8192;
        if (occupied.has(key)) continue;
        occupied.add(key);
        plant(px, pz, species, .56 + .78 * terraceRandom());
      }
    }
  }
  // Small exposed shelves support low growth. Large crowns need soil around the trunk.
  const treeGroups = new Map(treeModels.map(model => [model, Array.from({ length: 4 }, () => [] as number[])]));
  for (const [group, sites] of groups.slice(0, 6).entries()) {
    for (let i = 0; i < sites.length; i += 6) {
      const [x, y, z, scale, cos, sin] = sites.slice(i, i + 6);
      const rootHeight = y + .06 * scale;
      const rootDepth = Math.min(surface(x-3,z), surface(x+3,z), surface(x,z-3), surface(x,z+3));
      if (rootHeight < lagoonWaterY + 3.4 && rootDepth < rootHeight - 1) {
        groups[7 * 3 + 1].push(x, y, z, scale, cos, sin);
        continue;
      }
      const { mature, young } = treeForms[treeAt(seed, x, z, rootHeight - lagoonWaterY)];
      const variant = (Math.floor(x * 16) ^ Math.floor(z * 16)) >>> 0;
      const model = group < 3 ? mature[variant % mature.length] : young;
      const distance = Math.hypot(x - 32, z - 32);
      // Fixed zones allow both shadow maps and the camera to use the same mesh.
      const detail = reduced ? (distance < 46 ? 1 : distance < 120 ? 2 : 3)
        : distance < 44 ? 0 : distance < 105 ? 1 : distance < 250 ? 2 : 3;
      treeGroups.get(model)![detail].push(x, rootHeight, z, 1, cos, sin);
    }
  }
  const drawGroups: PlantGroup[] = [...treeGroups].flatMap(([{ id, canopy }, levels]) => {
    return levels.flatMap((sites, detail) => sites.length ? [{
      treeTemplate: id, canopy, vertices: shape(id, detail), instances: new Float32Array(sites),
    }] : []);
  });
  for (let group = 6; group < groups.length; group++) {
    if (!groups[group].length) continue;
    const species = Math.floor(group / 3), detail = group % 3;
    const accent = accentModels.get(species);
    const instances = new Float32Array(groups[group]);
    if (accent) {
      // These source models are taller than the former undergrowth templates.
      for (let i = 0; i < instances.length; i += 6) {
        instances[i+1] += .06 * instances[i+3];
        instances[i+3] *= accent.scale;
      }
    }
    const accentDetail = reduced ? Math.min(2, detail + 1) : detail;
    drawGroups.push({ instances, vertices: accent ? shape(accent.id, accentDetail) : plantTemplate(species, detail, reduced) });
  }
  return { count, templateCount: totalSpecies - 2 + treeModels.length, groups: drawGroups };
}
