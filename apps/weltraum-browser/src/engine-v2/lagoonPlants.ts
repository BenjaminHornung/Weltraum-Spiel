import { lagoonWaterY, type LagoonTerrain } from "./lagoonTerrain";
import { cellMeters } from "./protocol";
import type { LagoonPlantModel, LagoonPlantShape } from "./lagoonPlantModels";
import plantModels from "./lagoon-plant-models.json";
import lagoonDataset from "./terrains/lagune-plants.json";

export type PlantDataset = typeof lagoonDataset;

function modelId(id: string): LagoonPlantModel {
  if (!Object.hasOwn(plantModels.models, id)) throw Error(`Unknown plant model ${id}`);
  return id as LagoonPlantModel;
}

function weightedIndex(roll: number, cumulativeWeights: number[]) {
  return cumulativeWeights.findIndex(limit => roll < limit);
}

export function lagoonRandom(seed: number) {
  let state = seed >>> 0;
  return () => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return state / 4294967296;
  };
}

const plantRotations = [[1, 0], [0, 1], [-1, 0], [0, -1]] as const;

interface TreeModel { id: LagoonPlantModel; canopy: { height: number; radius: number } }

interface PlantGroup {
  templateId: LagoonPlantModel;
  treeTemplate?: LagoonPlantModel;
  canopy?: { height: number; radius: number };
  vertices: Float32Array<ArrayBuffer>;
  instances: Float32Array<ArrayBuffer>;
}

function relief(surface: (x: number, z: number) => number, x: number, z: number, height: number, probe: number) {
  return Math.max(Math.abs(height - surface(x + probe, z)), Math.abs(height - surface(x - probe, z)),
    Math.abs(height - surface(x, z + probe)), Math.abs(height - surface(x, z - probe)));
}

function treeAt(seed: number, x: number, z: number, aboveWater: number, weights: PlantDataset["treeWeights"]) {
  let hash = seed ^ Math.imul(Math.floor(x * 16), 0x27d4eb2d) ^ Math.imul(Math.floor(z * 16), 0x165667b1);
  hash = Math.imul(hash ^ (hash >>> 15), 0x85ebca6b);
  const roll = ((hash ^ (hash >>> 13)) >>> 0) % 100;
  return weightedIndex(roll, aboveWater < weights.lowHeight ? weights.low
    : aboveWater > weights.highHeight ? weights.high : weights.normal);
}

export function lagoonPlants(seed: number, surface: (x: number,z: number)=>number, shape: LagoonPlantShape,
    reduced = false, groundHeight = surface, terrain?: LagoonTerrain) {
  return placePlants(lagoonDataset, lagoonWaterY, seed, surface, shape, reduced, groundHeight, terrain);
}

export function placePlants(dataset: PlantDataset | null, waterY: number, seed: number,
    surface: (x: number, z: number) => number, shape: LagoonPlantShape, reduced = false,
    groundHeight = surface, terrain?: LagoonTerrain) {
  if (!dataset) return { count: 0, templateCount: 0, shelfGroups: [] as PlantGroup[], groups: [] as PlantGroup[] };
  const { canopyOverrides, scatter, placement, runners, terraces, cover, benches, vines, walls, hanging, crownRegion } = dataset;
  const [centerX, centerZ] = dataset.center;
  function tree(id: string): TreeModel {
    const key = modelId(id);
    const model = plantModels.models[key];
    const override = canopyOverrides.find(bounds => bounds.id === id);
    const canopy = override ? { height: override.height, radius: override.radius } : "canopy" in model ? model.canopy : undefined;
    if (!canopy) throw Error(`Missing canopy bounds for ${id}`);
    return { id: key, canopy };
  }
  const treeForms = dataset.treeForms.map(({ mature, young }) => ({ mature: mature.map(tree), young: tree(young) }));
  const treeModels = treeForms.flatMap(({ mature, young }) => [...mature, young]);
  const accentModels = new Map(dataset.accents.map(({ species, models }) => [species, models.map(modelId)]));
  const { firstColonySpecies: speciesCount, vineSpecies } = placement;
  const random = lagoonRandom(seed ^ scatter.seed);
  const totalSpecies = 1 + Math.max(1, ...accentModels.keys());
  const groups = Array.from({length:totalSpecies*3}, () => [] as number[]);
  const treeSites = new Map<string, {x:number;z:number}[]>();
  let count = 0;
  function plant(x:number,z:number,species:number, rng=random, rotation?:number, y=surface(x,z)) {
    if(y<waterY+(species >= speciesCount ? placement.colonyMinHeight : placement.baseMinHeight)) return false;
    const distance=Math.hypot(x-centerX,z-centerZ);
    const detailDistance = species === vineSpecies ? distance : distance / (species < 2 ? 1 : placement.detailScale);
    const detail=detailDistance<(reduced && species>=speciesCount ? placement.reducedColonyDetail[0] : placement.detail[0]) ? 0
      : detailDistance<(reduced && species>=speciesCount ? placement.reducedColonyDetail[1] : placement.detail[1]) ? 1 : 2;
    if(species<2) {
      const gx=Math.floor(x/placement.treeSpacing), gz=Math.floor(z/placement.treeSpacing);
      for(let iz=gz-1;iz<=gz+1;iz++) for(let ix=gx-1;ix<=gx+1;ix++) {
        if(treeSites.get(ix+","+iz)?.some(site=>Math.hypot(site.x-x,site.z-z)<placement.treeSpacing)) return false;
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
  for(let attempt=0;count<scatter.limit && attempt<scatter.attempts;attempt++) {
    const near=count<scatter.bandCounts[0], mid=count<scatter.bandCounts[1];
    const a=random()*Math.PI*2, r=Math.sqrt(random())*(scatter.radii[near?0:mid?1:2]);
    const x=centerX+Math.cos(a)*r, z=centerZ+Math.sin(a)*r;
    const y=surface(x,z), above=y-waterY;
    if(above<scatter.minHeight) continue;
    const ledge=Math.max(Math.abs(surface(x+scatter.ledgeProbe,z)-y),Math.abs(surface(x,z+scatter.ledgeProbe)-y));
    if(above>scatter.treeMinHeight && ledge<scatter.treeMaxLedge && random()<(scatter.treeChances[near?0:mid?1:2])) {
      if (plant(x,z,Number(random()<scatter.youngChance)) && near) {
        // Understory grows in colonies at the edge of a canopy, leaving the beach open.
        const colony = scatter.colonySize[0] + Math.floor(random()*scatter.colonySize[1]);
        for (let j=0; j<colony && count<scatter.limit; j++) {
          const angle = random()*Math.PI*2, radius = scatter.colonyRadius[0]+scatter.colonyRadius[1]*random();
          const px=x+Math.cos(angle)*radius, pz=z+Math.sin(angle)*radius;
          if (surface(px,pz)>waterY+scatter.understoryHeight) plant(px,pz,scatter.understorySpecies[weightedIndex(random(), scatter.understoryChances)]);
        }
      }
      continue;
    }
    if(above<scatter.beachHeight && random()<scatter.beachSkip) continue;
    const dominant=ledge>scatter.ledgeThreshold ? scatter.ledgeSpecies[random()<scatter.ledgeChance?0:1] : above<scatter.lowHeight ? scatter.lowSpecies : scatter.highSpecies;
    const patchSize=near ? scatter.nearPatch : scatter.farPatch;
    const patch=patchSize[0]+Math.floor(patchSize[1]*random());
    const reach=scatter.patchReach[0]+scatter.patchReach[1]*random();
    for(let j=0; j<patch && count<scatter.limit; j++) {
      const phi=random()*Math.PI*2, radius=reach*Math.sqrt(random());
      const px=x+Math.cos(phi)*radius,pz=z+Math.sin(phi)*radius;
      if(Math.abs(surface(px,pz)-y)>scatter.patchMaxSlope || surface(px,pz)<waterY+scatter.patchMinHeight) continue;
      const chance=random();
      const species=chance<scatter.dominantChance ? dominant : scatter.patchSpecies[weightedIndex(chance, scatter.patchChances)];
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
      const local=Math.hypot(x-centerX,z-centerZ)<runners.localRadius;
      const shoots=underTree ? (local ? runners.nearTreeShoots : runners.farTreeShoots) : 1;
      const reach=underTree ? runners.treeReach : runners.otherReach[0]+runners.otherReach[1]*random();
      const colonySpecies=underTree ? runners.treeSpecies : runners.otherSpecies[random()<runners.otherChance ? 0 : 1];
      for (let j=0;j<shoots;j++) {
        const angle=random()*Math.PI*2, radius=reach*Math.sqrt(random());
        const px=x+Math.cos(angle)*radius, pz=z+Math.sin(angle)*radius;
        const y=surface(px,pz);
        if(y<waterY+runners.height || Math.abs(y-surface(px+runners.probe,pz))>runners.slope ||
            Math.abs(y-surface(px,pz+runners.probe))>runners.slope) continue;
        const key=(Math.floor(px*5)+8192)*16384+Math.floor(pz*5)+8192;
        if(occupied.has(key)) continue;
        occupied.add(key);
        plant(px,pz,colonySpecies);
      }
    }
  }
  // On newly exposed benches, runners establish colonies between the existing plants.
  const terraceRandom = lagoonRandom(seed ^ terraces.seed);
  const colonySpacing = terraces.spacing;
  for (let z = terraces.min; z <= terraces.max; z += colonySpacing) {
    for (let x = terraces.min; x <= terraces.max; x += colonySpacing) {
      const cx = x + terraceRandom() * colonySpacing, cz = z + terraceRandom() * colonySpacing;
      const height = surface(cx, cz);
      if (height < waterY + terraces.height || Math.hypot(cx - centerX, cz - centerZ) > terraces.radius) continue;
      const edge = Math.max(Math.abs(height - surface(cx + terraces.edgeProbe, cz)), Math.abs(height - surface(cx, cz - terraces.edgeProbe)));
      if (terraceRandom() > (terraces.chances[edge > terraces.edgeThreshold ? 0 : height < waterY + terraces.lowHeight ? 1 : 2])) continue;
      const species = terraces.species[Math.floor(terraces.species.length * terraceRandom())];
      const radius = terraces.shootRadius[0] + terraces.shootRadius[1] * terraceRandom();
      for (let shoot = 0; shoot < terraces.shoots; shoot++) {
        const phi = terraceRandom() * 2 * Math.PI, r = Math.sqrt(terraceRandom()) * radius;
        const px = cx + Math.cos(phi) * r, pz = cz + Math.sin(phi) * r, y = surface(px, pz);
        if (y < waterY + terraces.shootHeight || Math.abs(y - height) > terraces.shootMaxStep || Math.abs(y - surface(px + terraces.shootProbe, pz - terraces.shootProbe)) > terraces.shootSlope) continue;
        const key = (Math.floor(px * 5) + 8192) * 16384 + Math.floor(pz * 5) + 8192;
        if (occupied.has(key)) continue;
        occupied.add(key);
        plant(px, pz, species);
      }
    }
  }
  // Dense low cover stays on terrace tops and seams; its RNG cannot move any existing plants.
  for (const region of cover.regions) {
    const rng = lagoonRandom(seed ^ region.seed);
    let placed = 0;
    for (let z = region.z0; z <= region.z1 && placed < region.limit; z += cover.spacing) {
      for (let x = region.x0; x <= region.x1 && placed < region.limit; x += cover.spacing) {
        const cx = x + (rng() - .5) * cover.jitter, cz = z + (rng() - .5) * cover.jitter;
        if (Math.hypot(cx - centerX, cz - centerZ) > region.radius) continue;
        const height = surface(cx, cz);
        if (height < waterY + cover.minHeight) continue;
        const slope = relief(surface, cx, cz, height, cover.slopeProbe);
        if (slope > cover.maxSlope) continue;
        const seam = relief(surface, cx, cz, height, cover.seamProbe) > cover.seamHeight;
        if (rng() > region.chances[seam ? 0 : 1]) continue;
        const shoots = 1 + Math.floor(rng() * (seam ? cover.seamShoots : cover.flatShoots));
        for (let j = 0; j < shoots && placed < region.limit; j++) {
          const angle = rng() * 2 * Math.PI, radius = cover.shootRadius[0] + rng() * cover.shootRadius[1];
          const px = cx + Math.cos(angle) * radius, pz = cz + Math.sin(angle) * radius;
          const species = cover.species[weightedIndex(rng(), region.weights)];
          if (plant(px, pz, species, rng)) placed++;
        }
      }
    }
  }
  const foregroundRandom = lagoonRandom(seed ^ benches.seed);
  let foregroundCoverCount = 0;
  const foregroundBenches = benches.regions;
  for (const bench of foregroundBenches) {
    for (let z = bench.z0; z <= bench.z1 && foregroundCoverCount < benches.limit; z += bench.spacing) {
      for (let x = bench.x0; x <= bench.x1 && foregroundCoverCount < benches.limit; x += bench.spacing) {
        const px = x + (foregroundRandom() - .5) * benches.jitter, pz = z + (foregroundRandom() - .5) * benches.jitter;
        const height = surface(px, pz);
        if (height < bench.minHeight || height > bench.maxHeight || height < waterY + benches.minHeight) continue;
        const slope = relief(surface, px, pz, height, benches.slopeProbe);
        if (slope > benches.maxSlope) continue;
        const speciesRoll = foregroundRandom();
        const species = benches.species[weightedIndex(speciesRoll, benches.weights)];
        if (plant(px, pz, species, foregroundRandom)) foregroundCoverCount++;
      }
    }
  }
  // The authored top face stays on the terrain edge; the geometry hangs at native scale.
  const vineRandom = lagoonRandom(seed ^ vines.seed);
  const vineHeight = plantModels.models[modelId(vines.model)].boundsMeters[1];
  const vineEdges = vines.edges;
  for (const edge of vineEdges) {
    const height = surface(edge.x, edge.z);
    const drop = height - surface(edge.x + edge.outwardX * vines.probe, edge.z + edge.outwardZ * vines.probe);
    if (drop < edge.minDrop || height - vineHeight <= waterY) continue;
    plant(edge.x, edge.z, vineSpecies, vineRandom, edge.rotation);
  }
  // Small native ferns and mosses follow the actual ledges as relief changes.
  const wallRandom = lagoonRandom(seed ^ walls.seed);
  const wallDirections = [[walls.dropProbe, 0], [-walls.dropProbe, 0], [0, walls.dropProbe], [0, -walls.dropProbe]] as const;
  const wallSites: { x: number; z: number }[] = [];
  const wallZones = walls.regions;
  for (const zone of wallZones) {
    let placed = 0;
    for (let z = zone.z0; z <= zone.z1 && placed < zone.limit; z += walls.stepZ) {
      for (let x = zone.x0; x <= zone.x1 && placed < zone.limit; x += walls.stepX) {
        const px = x + (wallRandom() - .5) * walls.jitter, pz = z + (wallRandom() - .5) * walls.jitter;
        const height = groundHeight(px, pz);
        if (height < waterY + walls.minHeight) continue;
        const flatness = relief(groundHeight, px, pz, height, walls.slopeProbe);
        if (flatness > walls.maxSlope || wallSites.some(site => Math.hypot(site.x - px, site.z - pz) < walls.spacing)) continue;
        const drops = wallDirections.map(([dx, dz]) => height - groundHeight(px + dx, pz + dz));
        const rotation = drops.indexOf(Math.max(...drops));
        if (drops[rotation] < walls.minDrop) continue;
        const species = walls.species[wallRandom() < walls.chance ? 0 : 1];
        if (plant(px, pz, species, wallRandom, rotation,height)) {
          wallSites.push({ x: px, z: pz });
          placed++;
        }
      }
    }
  }
  // One extra full-size vine can hang only where the measured wall clears sea level.
  const hangingRandom = lagoonRandom(seed ^ hanging.seed);
  let hangingVines = 0;
  for (let z = hanging.z0; z <= hanging.z1 && hangingVines < hanging.limit; z += hanging.stepZ) {
    for (let x = hanging.x0; x <= hanging.x1 && hangingVines < hanging.limit; x += hanging.stepX) {
      const px = x + (hangingRandom() - .5) * hanging.jitter, pz = z + (hangingRandom() - .5) * hanging.jitter;
      if (vineEdges.some(edge => Math.hypot(edge.x - px, edge.z - pz) < hanging.spacing)) continue;
      const height = groundHeight(px, pz);
      if (height - vineHeight <= waterY) continue;
      const flatness = relief(groundHeight, px, pz, height, walls.slopeProbe);
      if (flatness > walls.maxSlope) continue;
      const drops = wallDirections.map(([dx, dz]) => height - groundHeight(px + dx, pz + dz));
      const rotation = drops.indexOf(Math.max(...drops));
      if (drops[rotation] < hanging.minDrop) continue;
      if (plant(px, pz, vineSpecies, hangingRandom, rotation,height)) hangingVines++;
    }
  }
  // Small exposed shelves support low growth. Large crowns need soil around the trunk.
  const treeGroups = new Map(treeModels.map(model => [model, Array.from({ length: 4 }, () => [] as number[])]));
  for (const [group, sites] of groups.slice(0, 6).entries()) {
    for (let i = 0; i < sites.length; i += 6) {
      const [x, y, z, scale, cos, sin] = sites.slice(i, i + 6);
      const rootHeight = y;
      const rootDepth = Math.min(surface(x-placement.rootProbe,z), surface(x+placement.rootProbe,z), surface(x,z-placement.rootProbe), surface(x,z+placement.rootProbe));
      if (rootHeight < waterY + placement.minRootHeight && rootDepth < rootHeight - placement.rootTolerance) {
        groups[placement.shallowSpecies * 3 + 1].push(x, y, z, scale, cos, sin);
        continue;
      }
      const { mature, young } = treeForms[treeAt(seed, x, z, rootHeight - waterY, dataset.treeWeights)];
      const variant = (Math.floor(x * 16) ^ Math.floor(z * 16)) >>> 0;
      const model = group < 3 ? mature[variant % mature.length] : young;
      const distance = Math.hypot(x - centerX, z - centerZ);
      // Fixed zones allow both shadow maps and the camera to use the same mesh.
      const detail = reduced ? (distance < placement.reducedTreeDetail[0] ? 1 : distance < placement.reducedTreeDetail[1] ? 2 : 3)
        : distance < placement.treeDetail[0] ? 0 : distance < placement.treeDetail[1] ? 1 : distance < placement.treeDetail[2] ? 2 : 3;
      treeGroups.get(model)![detail].push(x, rootHeight, z, 1, cos, sin);
    }
  }
  function addMatureTree(id: LagoonPlantModel, x: number, z: number) {
    const y = surface(x, z);
    if (y < waterY + placement.minRootHeight) return false;
    const rootDepth = Math.min(surface(x - placement.rootProbe, z), surface(x + placement.rootProbe, z), surface(x, z - placement.rootProbe), surface(x, z + placement.rootProbe));
    if (rootDepth < y - placement.rootTolerance) return false;
    const slope = Math.max(Math.abs(y - surface(x - placement.rootProbe, z)), Math.abs(y - surface(x + placement.rootProbe, z)),
      Math.abs(y - surface(x, z - placement.rootProbe)), Math.abs(y - surface(x, z + placement.rootProbe)));
    if (slope > placement.rootTolerance) return false;
    const model = treeModels.find(candidate => candidate.id === id);
    if (!model) throw Error(`Missing mature plant model ${id}`);
    const distance = Math.hypot(x - centerX, z - centerZ);
    const detail = reduced ? (distance < placement.reducedTreeDetail[0] ? 1 : distance < placement.reducedTreeDetail[1] ? 2 : 3)
      : distance < placement.treeDetail[0] ? 0 : distance < placement.treeDetail[1] ? 1 : distance < placement.treeDetail[2] ? 2 : 3;
    const hash = (Math.imul(Math.floor(x * 16), 0x27d4eb2d) ^ Math.imul(Math.floor(z * 16), 0x165667b1)) >>> 0;
    const [cos, sin] = plantRotations[hash % plantRotations.length];
    treeGroups.get(model)![detail].push(x, y, z, 1, cos, sin);
    count++;
    return true;
  }
  for (const site of dataset.matureSites) addMatureTree(modelId(site.id), site.x, site.z);
  const mountainCrowns = crownRegion.models.map(modelId);
  const mountainRandom = lagoonRandom(seed ^ crownRegion.seed);
  let mountainTree = 0;
  for (let z = crownRegion.z0; z <= crownRegion.z1; z += crownRegion.spacing) {
    for (let x = crownRegion.x0; x <= crownRegion.x1; x += crownRegion.spacing) {
      const px = x + (mountainRandom() - .5) * crownRegion.jitter, pz = z + (mountainRandom() - .5) * crownRegion.jitter;
      if (mountainRandom() > crownRegion.chance) continue;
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
  const shelfGroups = terrain ? wallVegetation(dataset.shelves, waterY, seed, terrain, shape, reduced) : [];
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

function wallVegetation(shelves: PlantDataset["shelves"], waterY: number, seed: number, terrain: LagoonTerrain, shape: LagoonPlantShape, reduced: boolean): PlantGroup[] {
  const random = lagoonRandom(seed ^ shelves.seed);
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
  const models = [...shelves.groundModels, shelves.hangingModel].map(modelId).map(id => {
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
    return clear && (hanging || contacts>=shelves.minGroundContacts);
  }
  const vine=models[shelves.groundModels.length];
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
      if (top < -shelves.tipDepth) continue;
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
  for (let iz=shelves.hangingRegion.minCellZ; iz<shelves.hangingRegion.maxCellZ && vine.sites.length<6*shelves.hangingRegion.limit; iz++) for (let ix=shelves.hangingRegion.minCellX; ix<shelves.hangingRegion.maxCellX && vine.sites.length<6*shelves.hangingRegion.limit; ix++) {
    const x=(ix+.5)*cellMeters, z=(iz+.5)*cellMeters;
    const base=terrain.baseHeight(x,z);
    for (const span of [{bottom:0,top:base},...terrain.rockColumn(x,z)??[]]) {
      const y=span.top;
      if (y-plantModels.models[vine.id].boundsMeters[1]<=waterY+shelves.minHeight ||
          !plantRotations.some(([dx,dz])=>terrain.surface(x+dx*shelves.dropProbe,z+dz*shelves.dropProbe)<y-shelves.hangingDrop)) continue;
      if (vine.sites.some((v,i)=>i%6===0 && Math.hypot(v-x,vine.sites[i+2]-z)<shelves.hangingSpacing)) continue;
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
  for (let bz=shelves.groundRegion.z0; bz<shelves.groundRegion.z1; bz+=shelves.groundRegion.step) for (let bx=shelves.groundRegion.x0; bx<shelves.groundRegion.x1; bx+=shelves.groundRegion.step) {
    const start = Math.floor(random()*256), firstRotation = Math.floor(random()*4);
    const groundModel = models[Math.floor(random()*shelves.groundModels.length)];
    let placed = false;
    for (let j=0; j<256 && !placed; j+=5) {
      const index=(start+j)%256;
      const x=bx+((index%16)+.5)*cellMeters, z=bz+(Math.floor(index/16)+.5)*cellMeters;
      const center=column(x,z);
      const spans=center.spans??[];
      const openJoint=!spans.length && center.base!==terrain.placementSurface(x,z);
      if (!spans.length && !openJoint) continue;
      for (const y of [center.base,...spans.map(span=>span.top)]) {
        if (y <= waterY+shelves.minHeight) continue;
        if (!openJoint && !spans.some(span=>span.bottom>y) && !plantRotations.some(([dx,dz])=>
          terrain.surface(x+dx*shelves.dropProbe,z+dz*shelves.dropProbe)<y-shelves.groundDrop)) continue;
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
