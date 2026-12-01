import { lagoonWaterY, type LagoonTerrain } from "./lagoonTerrain";
import { cellMeters } from "./protocol";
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
const vineSpecies = speciesCount + 3;
const plantRotations = [[1, 0], [0, 1], [-1, 0], [0, -1]] as const;

interface TreeModel { id: LagoonPlantModel; canopy: { height: number; radius: number } }

function v41Tree(id: LagoonPlantModel): TreeModel {
  const model = plantModels.models[id];
  if (!("canopy" in model)) throw Error(`Missing canopy bounds for ${id}`);
  return { id, canopy: model.canopy };
}

const treeForms: readonly { mature: readonly TreeModel[]; young: TreeModel }[] = [
  { mature: [{ id: "P01_v02", canopy: { height: 7.4, radius: 3.6 } }, v41Tree("P05_v05"), v41Tree("P05_v06"),
    v41Tree("P24_v06"), v41Tree("P24_v07"), v41Tree("P09_v01"), v41Tree("P09_v02"), v41Tree("P09_v03")], young: v41Tree("P01_v04") },
  { mature: [{ id: "P02_v03", canopy: { height: 7.7, radius: 3.6 } }, v41Tree("P20_v06"), v41Tree("P20_v07"),
    v41Tree("P10_v01"), v41Tree("P10_v02"), v41Tree("P10_v03")], young: v41Tree("P02_v04") },
  { mature: [{ id: "P03_v02", canopy: { height: 6.3, radius: 2.7 } }, v41Tree("P22_v06"), v41Tree("P22_v07")], young: v41Tree("P03_v04") },
  { mature: [v41Tree("P16_v06"), v41Tree("P16_v07")], young: v41Tree("P16_v08") },
  { mature: [{ id: "P18_v01", canopy: { height: 6.4, radius: 3.4 } }], young: v41Tree("P18_v04") },
  { mature: [{ id: "P19_v01", canopy: { height: 6.5, radius: 3.2 } }], young: v41Tree("P19_v04") },
];
const treeModels = treeForms.flatMap(({ mature, young }) => [...mature, young]);

const accentModels = new Map<number, readonly LagoonPlantModel[]>([
  [3, ["P11_v01", "P11_v02", "P11_v03"]],
  [4, ["P11_v01", "P11_v02", "P11_v03"]],
  [5, ["P13_v01", "P13_v02", "P13_v03"]],
  [6, ["P30_v01"]],
  [7, ["P08_v01", "P08_v02", "P08_v03", "P26_v01", "P28_v01"]],
  [8, ["P08_v01", "P08_v02", "P08_v03"]],
  [9, ["P26_v01", "P28_v01"]],
  [10, ["P12_v01", "P12_v02", "P12_v03"]],
  [vineSpecies, ["P14_v03"]],
]);

interface PlantGroup {
  templateId: LagoonPlantModel;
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

export function lagoonPlants(seed: number, surface: (x: number,z: number)=>number, shape: LagoonPlantShape,
    reduced = false, groundHeight = surface, terrain?: LagoonTerrain) {
  const random = lagoonRandom(seed ^ 0x364fa81);
  const totalSpecies = speciesCount + 4;
  const groups = Array.from({length:totalSpecies*3}, () => [] as number[]);
  const treeSites = new Map<string, {x:number;z:number}[]>();
  let count = 0;
  function plant(x:number,z:number,species:number, rng=random, rotation?:number, y=surface(x,z)) {
    if(y<lagoonWaterY+(species >= speciesCount ? .28 : .48)) return false;
    const distance=Math.hypot(x-32,z-32);
    const detailDistance = species === vineSpecies ? distance : distance / (species < 2 ? 1 : .42);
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
    const [cos, sin] = plantRotations[rotation ?? Math.floor(rng() * plantRotations.length)];
    groups[species*3+detail].push(x,y,z,1,cos,sin);
    count++;
    return true;
  }
  for(let attempt=0;count<2400 && attempt<160000;attempt++) {
    const near=count<650, mid=count<1450;
    const a=random()*Math.PI*2, r=Math.sqrt(random())*(near?104:mid?268:980);
    const x=32+Math.cos(a)*r, z=32+Math.sin(a)*r;
    const y=surface(x,z), above=y-lagoonWaterY;
    if(above<.58) continue;
    const ledge=Math.max(Math.abs(surface(x+1.2,z)-y),Math.abs(surface(x,z+1.2)-y));
    if(above>2 && ledge<1.8 && random()<(near?.26:mid?.47:.85)) {
      if (plant(x,z,Number(random()<.34)) && near) {
        // Understory grows in colonies at the edge of a canopy, leaving the beach open.
        const colony = 2 + Math.floor(random()*5);
        for (let j=0; j<colony && count<2400; j++) {
          const angle = random()*Math.PI*2, radius = 1.4+2.9*random();
          const px=x+Math.cos(angle)*radius, pz=z+Math.sin(angle)*radius;
          if (surface(px,pz)>lagoonWaterY+1.4) plant(px,pz,random()<.52 ? 7 : 4);
        }
      }
      continue;
    }
    if(above<1.35 && random()<.83) continue;
    const dominant=ledge>.36 ? (random()<.55?7:5) : above<2.5 ? 3 : 6;
    const patch=near ? 7+Math.floor(13*random()) : 3+Math.floor(5*random());
    const reach=1.4+1.8*random();
    for(let j=0; j<patch && count<2400; j++) {
      const phi=random()*Math.PI*2, radius=reach*Math.sqrt(random());
      const px=x+Math.cos(phi)*radius,pz=z+Math.sin(phi)*radius;
      if(Math.abs(surface(px,pz)-y)>1.8 || surface(px,pz)<lagoonWaterY+.54) continue;
      const chance=random();
      const species=chance<.76 ? dominant : chance<.86 ? 4 : chance<.95 ? 5 : chance<.98 ? 6 : 7;
      plant(px,pz,species);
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
      const shoots=local ? (underTree ? 5 : 1) : (underTree ? 2 : 1);
      const reach=underTree ? 4.6 : 2.4+3.2*random();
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
        plant(px,pz,colonySpecies);
      }
    }
  }
  // On newly exposed benches, runners establish colonies between the existing plants.
  const terraceRandom = lagoonRandom(seed ^ 0x317ac09);
  const colonySpacing = 6.5;
  for (let z = -118; z <= 182; z += colonySpacing) {
    for (let x = -118; x <= 182; x += colonySpacing) {
      const cx = x + terraceRandom() * colonySpacing, cz = z + terraceRandom() * colonySpacing;
      const height = surface(cx, cz);
      if (height < lagoonWaterY + .38 || Math.hypot(cx - 32, cz - 32) > 150) continue;
      const edge = Math.max(Math.abs(height - surface(cx + 2.4, cz)), Math.abs(height - surface(cx, cz - 2.4)));
      if (terraceRandom() > (edge > .3 ? .95 : height < lagoonWaterY + .65 ? .38 : .76)) continue;
      const species = speciesCount + Math.floor(3 * terraceRandom());
      const radius = 1.6 + 1.4 * terraceRandom();
      for (let shoot = 0; shoot < 2; shoot++) {
        const phi = terraceRandom() * 2 * Math.PI, r = Math.sqrt(terraceRandom()) * radius;
        const px = cx + Math.cos(phi) * r, pz = cz + Math.sin(phi) * r, y = surface(px, pz);
        if (y < lagoonWaterY + .32 || Math.abs(y - height) > 1.5 || Math.abs(y - surface(px + .16, pz - .16)) > .25) continue;
        const key = (Math.floor(px * 5) + 8192) * 16384 + Math.floor(pz * 5) + 8192;
        if (occupied.has(key)) continue;
        occupied.add(key);
        plant(px, pz, species);
      }
    }
  }
  // Dense low cover stays on terrace tops and seams; its RNG cannot move any existing plants.
  const coverRandom = lagoonRandom(seed ^ 0x74e1bc3);
  let coverCount = 0;
  for (let z = -8; z <= 110 && coverCount < 1600; z += 1.8) {
    for (let x = -34; x <= 88 && coverCount < 1600; x += 1.8) {
      const cx = x + (coverRandom() - .5) * 1.2, cz = z + (coverRandom() - .5) * 1.2;
      if (Math.hypot(cx - 32, cz - 32) > 102) continue;
      const height = surface(cx, cz);
      if (height < lagoonWaterY + .62) continue;
      const slope = Math.max(Math.abs(height - surface(cx + .4, cz)), Math.abs(height - surface(cx - .4, cz)),
        Math.abs(height - surface(cx, cz + .4)), Math.abs(height - surface(cx, cz - .4)));
      if (slope > .26) continue;
      const seam = Math.max(Math.abs(height - surface(cx + 2.3, cz)), Math.abs(height - surface(cx - 2.3, cz)),
        Math.abs(height - surface(cx, cz + 2.3)), Math.abs(height - surface(cx, cz - 2.3)));
      if (coverRandom() > (seam > .3 ? .78 : .58)) continue;
      const shoots = 1 + Math.floor(coverRandom() * (seam > .3 ? 4 : 3));
      for (let j = 0; j < shoots && coverCount < 1600; j++) {
        const angle = coverRandom() * 2 * Math.PI, radius = .35 + coverRandom() * .85;
        const px = cx + Math.cos(angle) * radius, pz = cz + Math.sin(angle) * radius;
        const speciesRoll = coverRandom();
        const species = speciesRoll < .48 ? 9 : speciesRoll < .72 ? 7 : speciesRoll < .9 ? 8 : 6;
        if (plant(px, pz, species, coverRandom)) coverCount++;
      }
    }
  }
  const midCoverRandom = lagoonRandom(seed ^ 0x1f795a3);
  let midCoverCount = 0;
  for (let z = 24; z <= 70 && midCoverCount < 1200; z += 1.8) {
    for (let x = -32; x <= 38 && midCoverCount < 1200; x += 1.8) {
      const cx = x + (midCoverRandom() - .5) * 1.2, cz = z + (midCoverRandom() - .5) * 1.2;
      const height = surface(cx, cz);
      if (height < lagoonWaterY + .62 || Math.hypot(cx - 32, cz - 32) > 88) continue;
      const slope = Math.max(Math.abs(height - surface(cx + .4, cz)), Math.abs(height - surface(cx - .4, cz)),
        Math.abs(height - surface(cx, cz + .4)), Math.abs(height - surface(cx, cz - .4)));
      if (slope > .26) continue;
      const seam = Math.max(Math.abs(height - surface(cx + 2.3, cz)), Math.abs(height - surface(cx - 2.3, cz)),
        Math.abs(height - surface(cx, cz + 2.3)), Math.abs(height - surface(cx, cz - 2.3)));
      if (midCoverRandom() > (seam > .3 ? .82 : .64)) continue;
      const shoots = 1 + Math.floor(midCoverRandom() * (seam > .3 ? 4 : 3));
      for (let j = 0; j < shoots && midCoverCount < 1200; j++) {
        const angle = midCoverRandom() * 2 * Math.PI, radius = .35 + midCoverRandom() * .85;
        const px = cx + Math.cos(angle) * radius, pz = cz + Math.sin(angle) * radius;
        const speciesRoll = midCoverRandom();
        const species = speciesRoll < .52 ? 9 : speciesRoll < .74 ? 7 : speciesRoll < .9 ? 8 : 6;
        if (plant(px, pz, species, midCoverRandom)) midCoverCount++;
      }
    }
  }
  const foregroundRandom = lagoonRandom(seed ^ 0x4ca51d7);
  let foregroundCoverCount = 0;
  const foregroundBenches = [
    { x0: 11.5, x1: 19, z0: 10.8, z1: 14.7, spacing: .55, minHeight: 5.25, maxHeight: 5.5 },
    { x0: 9.6, x1: 12, z0: 14.8, z1: 20.3, spacing: .65, minHeight: 4.25, maxHeight: 5.125 },
  ];
  for (const bench of foregroundBenches) {
    for (let z = bench.z0; z <= bench.z1 && foregroundCoverCount < 110; z += bench.spacing) {
      for (let x = bench.x0; x <= bench.x1 && foregroundCoverCount < 110; x += bench.spacing) {
        const px = x + (foregroundRandom() - .5) * .16, pz = z + (foregroundRandom() - .5) * .16;
        const height = surface(px, pz);
        if (height < bench.minHeight || height > bench.maxHeight || height < lagoonWaterY + .62) continue;
        const slope = Math.max(Math.abs(height - surface(px + .25, pz)), Math.abs(height - surface(px - .25, pz)),
          Math.abs(height - surface(px, pz + .25)), Math.abs(height - surface(px, pz - .25)));
        if (slope > .25) continue;
        const speciesRoll = foregroundRandom();
        const species = speciesRoll < .54 ? 9 : speciesRoll < .95 ? 8 : 6;
        if (plant(px, pz, species, foregroundRandom)) foregroundCoverCount++;
      }
    }
  }
  // P14_v03's authored top face stays on the terrain edge; its geometry hangs at native scale.
  const vineRandom = lagoonRandom(seed ^ 0x52dba17);
  const vineHeight = plantModels.models["P14_v03"].boundsMeters[1];
  const vineEdges = [
    { x: -11.4375, z: 37.8125, outwardX: 0, outwardZ: -1, rotation: 2, minDrop: 8 },
    { x: -15.4375, z: 48.3125, outwardX: 0, outwardZ: -1, rotation: 2, minDrop: 5.5 },
    { x: -7.6875, z: 55.8125, outwardX: 1, outwardZ: 0, rotation: 3, minDrop: 3.5 },
  ];
  for (const edge of vineEdges) {
    const height = surface(edge.x, edge.z);
    const drop = height - surface(edge.x + edge.outwardX * .75, edge.z + edge.outwardZ * .75);
    if (drop < edge.minDrop || height - vineHeight <= lagoonWaterY) continue;
    plant(edge.x, edge.z, vineSpecies, vineRandom, edge.rotation);
  }
  // Small native ferns and mosses follow the actual ledges as relief changes.
  const wallRandom = lagoonRandom(seed ^ 0x6a2f9d1);
  const wallDirections = [[.9, 0], [-.9, 0], [0, .9], [0, -.9]] as const;
  const wallSites: { x: number; z: number }[] = [];
  const wallZones = [
    { x0: -28, x1: -8, z0: 32, z1: 68, limit: 16 },
    { x0: 1, x1: 25, z0: 42, z1: 72, limit: 8 },
  ];
  for (const zone of wallZones) {
    let placed = 0;
    for (let z = zone.z0; z <= zone.z1 && placed < zone.limit; z += 2.4) {
      for (let x = zone.x0; x <= zone.x1 && placed < zone.limit; x += 2.2) {
        const px = x + (wallRandom() - .5) * .8, pz = z + (wallRandom() - .5) * .8;
        const height = groundHeight(px, pz);
        if (height < lagoonWaterY + 1.4) continue;
        const flatness = Math.max(Math.abs(height - groundHeight(px + .25, pz)), Math.abs(height - groundHeight(px - .25, pz)),
          Math.abs(height - groundHeight(px, pz + .25)), Math.abs(height - groundHeight(px, pz - .25)));
        if (flatness > .16 || wallSites.some(site => Math.hypot(site.x - px, site.z - pz) < 2.5)) continue;
        const drops = wallDirections.map(([dx, dz]) => height - groundHeight(px + dx, pz + dz));
        const rotation = drops.indexOf(Math.max(...drops));
        if (drops[rotation] < 1.25) continue;
        const species = wallRandom() < .55 ? 8 : 9;
        if (plant(px, pz, species, wallRandom, rotation,height)) {
          wallSites.push({ x: px, z: pz });
          placed++;
        }
      }
    }
  }
  // One extra full-size vine can hang only where the measured wall clears sea level.
  const hangingRandom = lagoonRandom(seed ^ 0x25c1e49);
  let hangingVines = 0;
  for (let z = 33; z <= 68 && hangingVines < 1; z += 3.4) {
    for (let x = -28; x <= -8 && hangingVines < 1; x += 3.2) {
      const px = x + (hangingRandom() - .5) * .6, pz = z + (hangingRandom() - .5) * .6;
      if (vineEdges.some(edge => Math.hypot(edge.x - px, edge.z - pz) < 5)) continue;
      const height = groundHeight(px, pz);
      if (height - vineHeight <= lagoonWaterY) continue;
      const flatness = Math.max(Math.abs(height - groundHeight(px + .25, pz)), Math.abs(height - groundHeight(px - .25, pz)),
        Math.abs(height - groundHeight(px, pz + .25)), Math.abs(height - groundHeight(px, pz - .25)));
      if (flatness > .16) continue;
      const drops = wallDirections.map(([dx, dz]) => height - groundHeight(px + dx, pz + dz));
      const rotation = drops.indexOf(Math.max(...drops));
      if (drops[rotation] < 5.5) continue;
      if (plant(px, pz, vineSpecies, hangingRandom, rotation,height)) hangingVines++;
    }
  }
  // Small exposed shelves support low growth. Large crowns need soil around the trunk.
  const treeGroups = new Map(treeModels.map(model => [model, Array.from({ length: 4 }, () => [] as number[])]));
  for (const [group, sites] of groups.slice(0, 6).entries()) {
    for (let i = 0; i < sites.length; i += 6) {
      const [x, y, z, scale, cos, sin] = sites.slice(i, i + 6);
      const rootHeight = y;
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
  function addMatureTree(id: LagoonPlantModel, x: number, z: number) {
    const y = surface(x, z);
    if (y < lagoonWaterY + 3.4) return false;
    const rootDepth = Math.min(surface(x - 3, z), surface(x + 3, z), surface(x, z - 3), surface(x, z + 3));
    if (rootDepth < y - 1) return false;
    const slope = Math.max(Math.abs(y - surface(x - 3, z)), Math.abs(y - surface(x + 3, z)),
      Math.abs(y - surface(x, z - 3)), Math.abs(y - surface(x, z + 3)));
    if (slope > 1) return false;
    const model = treeModels.find(candidate => candidate.id === id);
    if (!model) throw Error(`Missing mature plant model ${id}`);
    const distance = Math.hypot(x - 32, z - 32);
    const detail = reduced ? (distance < 46 ? 1 : distance < 120 ? 2 : 3)
      : distance < 44 ? 0 : distance < 105 ? 1 : distance < 250 ? 2 : 3;
    const hash = (Math.imul(Math.floor(x * 16), 0x27d4eb2d) ^ Math.imul(Math.floor(z * 16), 0x165667b1)) >>> 0;
    const [cos, sin] = plantRotations[hash % plantRotations.length];
    treeGroups.get(model)![detail].push(x, y, z, 1, cos, sin);
    count++;
    return true;
  }
  addMatureTree("P05_v05", 7, 52);
  addMatureTree("P22_v07", 13, 50);
  const mountainCrowns = ["P05_v05", "P05_v06", "P20_v06", "P20_v07", "P22_v06", "P22_v07",
    "P24_v06", "P24_v07"] as const;
  const mountainRandom = lagoonRandom(seed ^ 0x5d1b3a7);
  let mountainTree = 0;
  for (let z = 420; z <= 640; z += 26) {
    for (let x = 20; x <= 228; x += 26) {
      const px = x + (mountainRandom() - .5) * 10, pz = z + (mountainRandom() - .5) * 10;
      if (mountainRandom() > .72) continue;
      if (addMatureTree(mountainCrowns[mountainTree % mountainCrowns.length], px, pz)) mountainTree++;
    }
  }
  const drawGroups: PlantGroup[] = [...treeGroups].flatMap(([{ id, canopy }, levels]) => {
    return levels.flatMap((sites, detail) => sites.length ? [{
      templateId: id, treeTemplate: id, canopy, vertices: shape(id, detail), instances: new Float32Array(sites),
    }] : []);
  });
  for (let group = 6; group < groups.length; group++) {
    if (!groups[group].length) continue;
    const species = Math.floor(group / 3), detail = group % 3;
    const models = accentModels.get(species);
    if (!models) throw Error(`Missing native plant models for species ${species}`);
    const variants = new Map<LagoonPlantModel, number[]>();
    const instances = groups[group];
    for (let i = 0; i < instances.length; i += 6) {
      const x = instances[i], z = instances[i+2];
      const hash = (Math.imul(Math.floor(x * 16), 0x27d4eb2d) ^ Math.imul(Math.floor(z * 16), 0x165667b1)) >>> 0;
      const id = models[hash % models.length];
      const groupInstances = variants.get(id) ?? [];
      groupInstances.push(...instances.slice(i, i + 6));
      variants.set(id, groupInstances);
    }
    const accentDetail = reduced ? Math.min(2, detail + 1) : detail;
    for (const [id, sites] of variants) {
      drawGroups.push({ templateId: id, instances: new Float32Array(sites), vertices: shape(id, accentDetail) });
    }
  }
  // Keep the established distribution and anchor its models to the final voxel surface.
  if (groundHeight !== surface) for (const { instances } of drawGroups) {
    for (let i=0;i<instances.length;i+=6) instances[i+1]=groundHeight(instances[i],instances[i+2]);
  }
  const shelfGroups = terrain ? wallVegetation(seed, terrain, shape, reduced) : [];
  for (const group of shelfGroups) count += group.instances.length / 6;
  drawGroups.push(...shelfGroups);
  return { count, shelfGroups, templateCount: new Set([...treeModels.map(model => model.id), ...[...accentModels.values()].flat()]).size,
    groups: drawGroups };
}

// Compress horizontal mesh faces into conservative plant envelopes per terrain column.
// Anchors are snapped to cell centres, so the same rotated envelope fits every site.
function plantFootprint(mesh: Float32Array, c: number, s: number) {
  const columns = new Map<number, { dx: number; dz: number; low: number; high: number }>();
  const pitch = plantModels.pitchMeters;
  for (let q = 0; q < mesh.length; q += 24) {
    const face = mesh[q+3] % 8;
    if (face !== 2 && face !== 3) continue;
    let minX = Infinity, minZ = Infinity, maxX = -Infinity, maxZ = -Infinity;
    for (let v = q; v < q + 24; v += 4) {
      minX = Math.min(minX,mesh[v]); maxX = Math.max(maxX,mesh[v]);
      minZ = Math.min(minZ,mesh[v+2]); maxZ = Math.max(maxZ,mesh[v+2]);
    }
    for (let z = minZ + pitch/2; z < maxZ; z += pitch) for (let x = minX + pitch/2; x < maxX; x += pitch) {
      const dx = Math.floor(.5 + (c*x-s*z)/cellMeters), dz = Math.floor(.5 + (s*x+c*z)/cellMeters);
      const key = dx + dz*256, y = mesh[q+1];
      const col = columns.get(key);
      if (col) { col.low = Math.min(col.low,y); col.high = Math.max(col.high,y); }
      else columns.set(key,{dx,dz,low:y,high:y});
    }
  }
  return [...columns.values()];
}

function wallVegetation(seed: number, terrain: LagoonTerrain, shape: LagoonPlantShape, reduced: boolean): PlantGroup[] {
  const random = lagoonRandom(seed ^ 0x7f368d1);
  const cache = new Map<number, {base:number; spans:ReturnType<LagoonTerrain["rockColumn"]>}>();
  function column(x:number,z:number) {
    const key = Math.floor(x/cellMeters) + 4096*Math.floor(z/cellMeters);
    let col = cache.get(key);
    if (!col) {
      col = {base:terrain.baseHeight(x,z),spans:terrain.rockColumn(x,z)};
      cache.set(key,col);
    }
    return col;
  }
  const models = (["P08_v01","P08_v02","P08_v03","P26_v01","P28_v01","P14_v03"] as const).map(id => {
    const vertices = shape(id, reduced ? 1 : 0);
    return { id, vertices, sites:[] as number[], footprints:plantRotations.map(([c,s])=>plantFootprint(vertices,c,s)) };
  });
  function fits(footprint:ReturnType<typeof plantFootprint>, x:number, y:number, z:number, hanging:boolean) {
    let contacts=0;
    const clear=footprint.every(({dx,dz,low,high})=>{
      const col=column(x+dx*cellMeters,z+dz*cellMeters);
      if (col.base>y+low || col.spans?.some(span=>span.top>y+low && span.bottom<y+high)) return false;
      if (low===0 && (col.base===y || col.spans?.some(span=>span.top===y))) contacts++;
      return true;
    });
    return clear && (hanging || contacts>=2);
  }
  const vine=models[5];
  // Sample the side faces of authored attachment voxels near the vine's top.
  const tips=plantRotations.map(([c,s])=>{
    const result:{dx:number;dz:number;dy:number}[]=[];
    for (let q=0;q<vine.vertices.length;q+=24) {
      const face=vine.vertices[q+3]%8, axis=face>>1;
      if (axis===1) continue;
      let x=Infinity,z=Infinity,top=-Infinity;
      for (let v=q;v<q+24;v+=4) {
        x=Math.min(x,vine.vertices[v]); z=Math.min(z,vine.vertices[v+2]); top=Math.max(top,vine.vertices[v+1]);
      }
      if (top<-1) continue;
      const sign=face%2 ? 1 : -1;
      x+=axis===0 ? sign*.001 : plantModels.pitchMeters/2;
      z+=axis===2 ? sign*.001 : plantModels.pitchMeters/2;
      const dx=Math.floor(.5+(c*x-s*z)/cellMeters),dz=Math.floor(.5+(s*x+c*z)/cellMeters);
      x-=axis===0 ? sign*.002 : 0; z-=axis===2 ? sign*.002 : 0;
      if (dx!==Math.floor(.5+(c*x-s*z)/cellMeters) || dz!==Math.floor(.5+(s*x+c*z)/cellMeters))
        result.push({dx,dz,dy:top});
    }
    return result;
  });
  // The model's upper tendril touches an exposed rock face, with its body over open air.
  for (let iz=248; iz<552 && vine.sites.length<18; iz++) for (let ix=-280; ix<-32 && vine.sites.length<18; ix++) {
    const x=(ix+.5)*cellMeters, z=(iz+.5)*cellMeters;
    const base=terrain.baseHeight(x,z);
    for (const span of [{bottom:0,top:base},...terrain.rockColumn(x,z)??[]]) {
      const y=span.top;
      if (y-plantModels.models.P14_v03.boundsMeters[1]<=lagoonWaterY+.35 ||
          !plantRotations.some(([dx,dz])=>terrain.surface(x+dx*.75,z+dz*.75)<y-7.25)) continue;
      if (vine.sites.some((v,i)=>i%6===0 && Math.hypot(v-x,vine.sites[i+2]-z)<6)) continue;
      let attached=false;
      for (let rotation=0;rotation<4 && !attached;rotation++) {
        for (const tip of tips[rotation]) {
          const px=x-tip.dx*cellMeters,pz=z-tip.dz*cellMeters;
          const anchorY=y-tip.dy;
          if (!fits(vine.footprints[rotation],px,anchorY,pz,true)) continue;
          vine.sites.push(px,anchorY,pz,1,...plantRotations[rotation]);
          attached=true;
          break;
        }
      }
    }
  }
  // One colony per two-metre patch. Seek an exposed surface inside a joint first.
  for (let bz=10; bz<72; bz+=2) for (let bx=-30; bx<32; bx+=2) {
    const start = Math.floor(random()*256), firstRotation = Math.floor(random()*4);
    const groundModel = models[Math.floor(random()*5)];
    let placed = false;
    for (let j=0; j<256 && !placed; j+=5) {
      const index=(start+j)%256;
      const x=bx+((index%16)+.5)*cellMeters, z=bz+(Math.floor(index/16)+.5)*cellMeters;
      const center=column(x,z);
      const spans=center.spans??[];
      const openJoint=!spans.length && center.base!==terrain.placementSurface(x,z);
      if (!spans.length && !openJoint) continue;
      for (const y of [center.base,...spans.map(span=>span.top)]) {
        if (y <= lagoonWaterY+.35) continue;
        if (!openJoint && !spans.some(span=>span.bottom>y) && !plantRotations.some(([dx,dz])=>
          terrain.surface(x+dx*.75,z+dz*.75)<y-.75)) continue;
        for (let turn=0; turn<4 && !placed; turn++) {
          const rotation=(firstRotation+turn)%4, [c,s]=plantRotations[rotation];
          if (fits(groundModel.footprints[rotation],x,y,z,false)) {
            groundModel.sites.push(x,y,z,1,c,s);
            placed=true;
          }
        }
        if (placed) break;
      }
    }
  }
  return models.filter(model=>model.sites.length).map(({id,vertices,sites})=>
    ({templateId:id,vertices,instances:new Float32Array(sites)}));
}
