import { lagoonWaterY } from "./lagoonTerrain";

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
  if (species < 2) {
    const high = species === 0 ? 6.7 : 4.4;
    const lean = species === 0 ? 1.10 : -.70;
    const bodyColor = species === 0 ? 3 : 5;
    const capColor = bodyColor + 1;
    if (detail === 2) {
      // At 230 m the crown silhouette matters more than the individual boughs.
      box(0,0,0,.88,high*.68,.84,0);
      box(lean*.5,high*.57,0,1.25,high*.31,.62,1);
      const radius=species === 0 ? 2.75 : 1.70;
      box(lean-radius*.34,high*.70,0,radius*1.28,.80,radius,bodyColor);
      box(lean+radius*.35,high*.82,0,radius*1.30,.92,radius*1.23,bodyColor);
      box(lean+radius*.22,high*.82+.76,0,radius,.48,radius*.94,capColor);
      return new Float32Array(vertices);
    }
    wood(0,0,0, -.20,high*.34,.28, 1.03,.68);
    wood(-.20,high*.34,.28, lean,high*.76,-.13, .70,.46);
    const branches = detail === 0 ? 7 : detail === 1 ? 5 : 3;
    for (let i = 0; i < branches; i++) {
      const angle = 6.283*(i+.21*random())/branches;
      const radius = (species === 0 ? 2.75 : 1.45)*(.64+.48*random());
      const x = lean + Math.cos(angle)*radius, z = Math.sin(angle)*radius;
      const y = high*(.62 + .37*random()) + (species === 1 ? .85*Math.cos(angle) : 0);
      const forkX = lean + (x-lean)*.53, forkZ = z*.58;
      const forkY = Math.min(y-.15,high*.55 + .18*radius);
      wood(lean, high*.42, -.13, forkX, forkY, forkZ, .48,.26);
      wood(forkX, forkY, forkZ, x, y+.05, z, .26,.12);
      const width = (species === 0 ? 2.8 : 2.1)*(.86+.35*random());
      const depth = width*(.72+.31*random());
      const strips = detail === 0 ? 5 : 3;
      // An elliptical lobe has a convex sunlit top, a scalloped rim and a hanging underside.
      for (let j=0; j<strips; j++) {
        const u = 2*(j+.5)/strips-1;
        const arc = Math.sqrt(1-u*u);
        const px = x+u*width*.5;
        const pz = z + Math.sin(angle+u*2)*width*.09;
        const bottom = y-.28*arc+random()*.09;
        const thickness = .22 + .72*arc;
        box(px,bottom,pz, width/strips+.015,thickness,depth*arc*(.89+.11*random()),
          species===0 ? 3 : 5);
        const cap = bottom+thickness-.06;
        box(px,cap,pz-.08, width/strips+.018,.16+.28*arc,depth*arc*.83,
          random()<.18 ? bodyColor : capColor);
        if(detail === 0 && j % 2 === 1) {
          const slip = (j===3 ? -1 : 1)*depth*arc*.43;
          box(px,cap-.23,pz+slip, width/strips*.82,.36,.43,6);
          const fall = .35 + 1.68*random();
          box(px,bottom-fall,pz+slip,.075,fall+.18,.105,5);
          box(px+.04,bottom-fall+.13,pz+slip,.19,.32,.18,3);
        }
      }
      if(detail === 0) {
        const rx = Math.cos(angle), rz = Math.sin(angle);
        wood(rx*1.25,0,rz*1.25,0,.85,0,.15,.37);
      }
    }
  } else if (species === 2 || species === 3) {
    const stems = detail === 0 ? 7 : 3;
    for (let i = 0; i < stems; i++) {
      const a = i*2.399, r = i===0 ? 0 : .10+.24*random();
      const dx=Math.cos(a), dz=Math.sin(a);
      const h = .31 + (i===0 ? .92 : .84*random());
      // Most of the stem is green. Colour is concentrated at the flower or succulent tip.
      box(r*dx,0,r*dz,.09,h*.44,.09,5);
      box(r*dx+.055*dx,h*.40,r*dz+.055*dz,.115,h*.31,.11,species===2?6:9);
      box((r+.12)*dx,h*.69,(r+.12)*dz,.13,h*.23,.12,species===2?7:9);
      box((r+.145)*dx,h*.89,(r+.145)*dz,.067,h*.17,.07,species===2?8:10);
      if(detail===0) box((r+.08)*dx,h*.19,(r+.08)*dz,.22,.095,.16,5);
    }
  } else if (species >= speciesCount) {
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
        for(let side=0;side<2;side++) for(const index of [0,1,2,0,2,3]) {
          const [x,y]=corners[side ? 3-index : index];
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
      const c = species===4 ? 11 : species===5 ? 13 : 5;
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

export function lagoonPlants(seed: number, surface: (x: number,z: number)=>number, reduced = false) {
  const random = lagoonRandom(seed ^ 0x364fa81);
  const totalSpecies = speciesCount + 3;
  const groups = Array.from({length:totalSpecies*3}, () => [] as number[]);
  const treeSites = new Map<string, {x:number;z:number}[]>();
  let count = 0;
  function plant(x:number,z:number,species:number,scale:number) {
    const y=surface(x,z);
    if(y<lagoonWaterY+.48) return false;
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
  return { count, templateCount:totalSpecies, groups:groups.flatMap((instances,i)=>
    instances.length ? [{species:Math.floor(i/3),
      canopy: i<3 ? {height:5.8, radius:2.4} : i<6 ? {height:3.9, radius:1.65} : undefined,
      vertices:plantTemplate(Math.floor(i/3),i%3,reduced),
      instances:new Float32Array(instances)}] : []) };
}
