import type { BiomeAppearance } from "./biomeAppearance";
import { landscapeShadowSampling, shadowCoordinates } from "./landscapeShadows";
import { canopyOrigin, canopySpan } from "./canopyShade";
import { srgbColorWGSL } from "./colorSpace";
import { cloudShader } from "./umwelt/clouds";
import { airShader } from "./umwelt/airView";
import { rainShader } from "./umwelt/rainView";
import { windPosition } from "./umwelt/windPlants";

export function landscapeShader(style: BiomeAppearance, reduced: boolean,quality=reduced?1:3,effects?:URLSearchParams) {
  const enabled=(name:string)=>effects?.get(name)!=="0";
  const rgb = (values: readonly number[]) => `vec3f(${values.join(",")})`;
  const materialSurface = style.groundSurface === "materials";
  const uniformSurface = style.groundSurface === "uniform" || materialSurface;
  const leaves = style.foliage.length ? style.foliage : [[0, 0, 0]];
  const blockEmission = Object.entries(style.blockEmission ?? {});
  const materialLighting = materialSurface ? /* wgsl */ `
fn landscapeColor(pixel:vec2i,p:vec4f,surface:vec4f)->vec3f {
  let normal=normalize(surface.xyz);
  let visibility=sunVisibility(p.xyz,normal);
  let skyVisibility=landscapeAmbient(p.xyz,normal,0.);
  var light=vec2f(1.);
  var albedo:vec3f;
  var emission=vec3f(0);
  if(surface.w>=8.) {
    let leaf=leaves[min(${leaves.length-1}u,u32(surface.w)-8u)];
    let dry=mix(leaf,vec3f(dot(leaf,vec3f(.30,.58,.12))),.24);
    albedo=dry*vec3f(.89,.76,.62)*(.73+.24*grain(floor(p.xyz*16.)));
  } else {
    let ground=blockSurface(visibleMaterial(p.xyz,normal,surface.w));
    let cell=floor((p.xyz-normal*.002)*8.);
    let grains=grain(cell);
    let band=floor((cell.y+floor(3.*sin(.017*cell.x)+1.5*sin(.04*cell.z)))*.22);
    let layer=grain(vec3f(band,5.,1.));
    let detail=1.-smoothstep(80.,225.,length(frame.eye.xyz-p.xyz));
    let stone=vec3f(1.03,.86,.81)*(.48+.84*layer+.32*(grains-.5)*detail);
    let sand=vec3f(1.14,1.10,1.12)*(.86+.18*grains+.12*mineralNoise(p.xz*.19));
    albedo=ground.albedo*select(vec3f(1.),select(sand,stone,ground.kind==1u),ground.kind==1u || ground.kind==3u);
    ${blockEmission.length ? "emission=materialEmission(ground.kind);" : ""}
    if(p.w<1.5) { light=reconstructLight(pixel,p,surface); }
  }
  // Uniform sky radiance integrates to pi*L irradiance on an open Lambertian hemisphere.
  let ambient=(${rgb(style.ambientBase)}+${rgb(style.ambientOpen)}*light.y)*skyVisibility;
  let direct=${rgb(style.sunTint)}*f32(${style.directIrradiance})/3.14159265
    *max(0.,dot(normal,frame.sun.xyz))*min(visibility,light.x);
  return albedo*(ambient*ambientWeather()+direct*solarFilter(p.xyz))+emission;
}` : "";
  return /* wgsl */ `
${shadowCoordinates}
${landscapeShadowSampling(reduced)}
@group(0) @binding(11) var dome: texture_2d<f32>;
@group(0) @binding(12) var domeSampler: sampler;
@group(0) @binding(13) var canopy: texture_2d<f32>;
const seaLevel = ${style.waterLevel.toFixed(3)};
@group(0) @binding(18) var waterColumns: texture_2d<u32>;
fn insideWaterDomain(xz:vec2f)->bool {
  return frame.right.w>0. && all(xz>=vec2f(0)) && all(xz<vec2f(64));
}
fn wetCell(mask:vec4u, y:i32)->bool {
  return y>=0 && y<128 && (mask[u32(y)>>5u] & (1u<<(u32(y)&31u)))!=0u;
}
fn floodedDepth(p:vec3f)->f32 {
  if(!insideWaterDomain(p.xz)){return max(0.,seaLevel-p.y);}
  if(p.y>=frame.right.w){return 0.;}
  let mask=textureLoad(waterColumns,vec2i(p.xz*8.),0);
  let first=i32(floor(p.y*8.));
  var y=first;
  while(wetCell(mask,y)){y++;}
  return select(0.,f32(y)*.125-p.y,y>first);
}
// Traverse only the portion of the ray inside the simulated volume before opaque geometry.
// Outside that box the open sea remains a fixed boundary.
fn waterHit(ray:vec3f,limit:f32)->f32 {
  let eye=frame.eye.xyz;
  let inv=1./select(ray,vec3f(.0000001),abs(ray)<vec3f(.0000001));
  let sea=(seaLevel-eye.y)*inv.y;
  var fixedHit=limit;
  if(sea>0. && sea<limit && !insideWaterDomain(eye.xz+ray.xz*sea)){fixedHit=sea;}
  if(frame.right.w<=0.){return fixedHit;}
  let a=-eye*inv;
  let b=(vec3f(64.,frame.right.w,64.)-eye)*inv;
  let lo=min(a,b); let hi=max(a,b);
  var t=max(0.,max(lo.x,max(lo.y,lo.z)));
  let end=min(fixedHit,min(hi.x,min(hi.y,hi.z)));
  if(t>=end){return fixedHit;}
  var cell=clamp(vec3i(floor((eye+ray*(t+.00001))*8.)),vec3i(0),vec3i(511,127,511));
  let stride=select(vec3i(-1),vec3i(1),inv>vec3f(0));
  var edge=((vec3f(cell)+vec3f(max(stride,vec3i(0))))*.125-eye)*inv;
  let delta=abs(inv)*.125;
  var immersed=false;
  for(var i=0;i<1152;i++){
    let mask=textureLoad(waterColumns,cell.xz,0);
    let wet=wetCell(mask,cell.y);
    if(i==0 && t==0.){immersed=wet;}
    if(wet!=immersed){return t;}
    t=min(edge.x,min(edge.y,edge.z));
    if(t>=end){break;}
    let crossAxis=edge<=vec3f(t);
    cell+=select(vec3i(0),stride,crossAxis);
    edge+=select(vec3f(0),delta,crossAxis);
  }
  if(immersed && end<fixedHit && (eye.y+ray.y*end)>=frame.right.w-.0001){return end;}
  return fixedHit;
}
fn vegetationMask(point: vec3f) -> vec2f {
  let uv=(point.xz-vec2f(${canopyOrigin}.0))/${canopySpan}.0;
  if(any(uv<=vec2f(0)) || any(uv>=vec2f(1))) {return vec2f(0);}
  return textureSampleLevel(canopy,domeSampler,uv,0).rg;
}

fn lagoonRay(pixel: vec2f) -> vec3f {
  let ndc = vec2f(2.0,-2.0)*pixel/frame.screen.xy+vec2f(-1,1);
  return normalize(frame.forward.xyz + ndc.x*frame.screen.z*frame.screen.w*frame.right.xyz +
    ndc.y*frame.screen.z*frame.up.xyz);
}
${cloudShader(reduced)}
${airShader(true,reduced,quality)}
${rainShader(quality)}
fn skyColor(dir: vec3f) -> vec3f {
  if(${enabled("himmel")} && air.light.z>.5){return skyWeather(dir);}
  let uv = vec2f(atan2(dir.z,dir.x)*.15915494+.5, clamp(dir.y,0.002,.998));
  return textureSampleLevel(dome,domeSampler,uv,0).rgb;
}
fn fogColor(color:vec3f, point:vec3f) -> vec3f {
  let d=length(point-frame.eye.xyz);
  ${materialSurface ? `let transmittance=exp(-max(0.,d-f32(${style.hazeStart}))*${style.hazeDensity});
  return mix(${rgb(style.haze)},color,transmittance);` : `let luminance = dot(color,vec3f(.2126,.7152,.0722));
  let graded = max(vec3f(0),mix(vec3f(luminance),color,.94));
  let distanceHaze=1-exp(-max(0.,d-f32(${style.hazeStart}))*${style.hazeDensity});
  let mist=mix(${rgb(style.haze)},vec3f(.91,.70,.65),air.light.y);
  return mix(graded,mist*ambientWeather(),.74*distanceHaze);`}
}
fn grain(p:vec3f) -> f32 {
  let q=fract(p*vec3f(.1031,.1030,.0973));
  let n=q+dot(q,q.yzx+33.33);
  return fract((n.x+n.y)*n.z);
}
fn mineralNoise(p:vec2f) -> f32 {
  let base=floor(p);
  let fade=smoothstep(vec2f(0),vec2f(1),fract(p));
  return mix(mix(grain(vec3f(base,1)),grain(vec3f(base+vec2f(1,0),1)),fade.x),
    mix(grain(vec3f(base+vec2f(0,1),1)),grain(vec3f(base+vec2f(1),1)),fade.x),fade.y);
}
fn sandShelf(height:f32) -> f32 {
  return smoothstep(-1.3,-.43,height)*(1.-smoothstep(.4,.96,height));
}
struct GroundSurface { albedo:vec3f, wash:f32, kind:u32 }
${materialSurface ? `fn blockSurface(id:u32) -> GroundSurface {
  switch id {
    ${Object.entries(style.blockMaterials ?? {}).map(([id, color]) => `case ${Number(id)}u: { return GroundSurface(${rgb(color)},0.,${Number(id)}u); }`).join("\n")}
    default: { return GroundSurface(${rgb(style.uniformAlbedo!)},0.,0u); }
  }
}` : ""}
${materialSurface && blockEmission.length ? `fn materialEmission(id:u32) -> vec3f {
  switch id {
    ${blockEmission.map(([id, color]) => `case ${Number(id)}u: { return ${rgb(color)}; }`).join("\n")}
    default: { return vec3f(0); }
  }
}` : ""}
fn groundColor(point:vec3f,n:vec3f, planted: f32) -> GroundSurface {
  ${uniformSurface ? `return GroundSurface(${rgb(style.uniformAlbedo!)},0.,1u);` : `
  let position=point-n*.002;
  let cell=floor(position*8);
  let grit=grain(cell);
  let broad=sin(point.x*.40+sin(point.z*.27))*sin(point.z*.6+point.x*.13);
  let beds=sin(point.y*9.0+sin(point.z*.32)+sin(point.x*.17));
  let height=point.y-seaLevel;
  let dryMaterial=smoothstep(0.,.35,height);
  let upward=max(0.,n.y);
  let wetness=1.-smoothstep(0.,.32,height);
  let sand=mix(${rgb(style.sand)},${rgb(style.wetSand)},wetness)*(.85+.30*grit);
  let site=mineralNoise(floor(point.xz*2.)*.075);
  let oldTint=mix(${srgbColorWGSL(.79,.70,.59)},${srgbColorWGSL(.80,.78,.72)},upward);
  let oldSeam=1.-smoothstep(.07,.26,abs(beds));
  let oldInclusions=smoothstep(.68,.96,grit)*(.16+.18*site);
  let oldRock=mix(oldTint,${srgbColorWGSL(.62,.57,.52)},oldInclusions)
    *(.96+.09*beds+.08*broad+.12*(grit-.5)-.31*oldSeam*(1.-.6*upward));
  let mineralTint=mix(${rgb(style.stoneFace)},${rgb(style.stoneTop)},upward);
  let inclusions=smoothstep(.70,.98,grit)*(.34+.23*site);
  let stoneTone=mineralNoise((position.xz+position.y*vec2f(.39,-.51))*1.46);
  // Bedding and worn joints follow the world grid even on a merged wall quad.
  let detail=1.-smoothstep(70.,190.,length(position-frame.eye.xyz));
  let stratum=grain(vec3f(floor(cell.xz*.41),cell.y));
  let seam=1.-smoothstep(.06,.36,abs(beds+.5*(stoneTone-.5)));
  let chipped=smoothstep(.72,.93,grit+.18*(stoneTone-.5));
  let slab=(.29+.34*stoneTone+1.40*stratum)*(1.-.78*chipped)*(1.-.78*seam*(1.-.6*upward));
  let dryRock=mix(mineralTint,${rgb(style.mineralGrain)},inclusions*detail)
    *mix(.87+.16*broad,slab,detail);
  // Keep the established submerged rock treatment while replacing dry bed-like seams.
  let rock=mix(oldRock,dryRock,dryMaterial);
  // Low sand accumulates on gentle ground. Rock continues down into the wash
  // at exposed headlands, including the sides of detached blocks.
  let exposure=height + (site-.5)*2.2 + .23*broad + (1.-upward)*mix(1.05,.20,sandShelf(height));
  let stone=smoothstep(.42,.76,exposure);
  let wash=stone*(1.-smoothstep(.10,.76,height)) * smoothstep(-.9,-.25,height);
  let mineral=mix(mix(sand,rock,stone),${rgb(style.wetStone)}*(.84+.13*beds+.13*grit),wash);
  var cover=upward*smoothstep(.32,.67,.72*planted+.48*site+(grit-.5)*.25)
    *smoothstep(.62,1.65,height);
  var sod=mix(${rgb(style.highland)},${rgb(style.grassTips)},.14+.52*grit)*(.88+.17*broad);
  let distance=max(abs(point.x-10.),abs(point.z-8.));
  if(distance>310. && height>2.) {
    let woodland=mineralNoise(point.xz*.038);
    let forest=smoothstep(.29,.64,woodland+.30*upward)*smoothstep(2.,11.,height)*smoothstep(310.,420.,distance);
    cover=max(cover,.90*forest);
    sod=mix(sod,${srgbColorWGSL(.22,.38,.20)}*(.80+.31*woodland),forest);
  }
  let substrate=select(1u,2u,stone>.5);
  let kind=select(select(substrate,3u,cover*.91>.5),4u,wash>.5);
  return GroundSurface(mix(mineral,sod,cover*.91),wash,kind);`}

}
const leaves=array<vec3f,${leaves.length}>(${leaves.map(rgb).join(",")});

struct PlantVertexOutput {
  @builtin(position) @invariant clip: vec4f,
  @location(0) point: vec3f,
  @location(1) @interpolate(flat) normal: vec3f,
  @location(2) @interpolate(flat) body: f32,
}

${windPosition}
fn plantGeometry(local:vec4f,origin:vec4f,rotation:vec2f)->PlantVertexOutput {
  let axis=u32(local.w)%8u;
  var n=vec3f(0);
  n[axis/2u]=select(-1.,1.,axis%2u==1u);
  let c=round(rotation.x); let s=round(rotation.y);
  let p=plantPoint(local,origin,rotation);
  let rel=p-frame.eye.xyz; let depth=dot(rel,frame.forward.xyz);
  let clip=vec4f(dot(rel,frame.right.xyz)/(frame.screen.z*frame.screen.w),
    dot(rel,frame.up.xyz)/frame.screen.z,depth*clipScale(true)-clipNear,depth);
  return PlantVertexOutput(clip,p,vec3f(c*n.x-s*n.z,n.y,s*n.x+c*n.z),8.+floor(local.w/8.));
}

@vertex fn plantVertex(@location(0) local:vec4f,@location(1) origin:vec4f,@location(2) rotation:vec2f)->PlantVertexOutput {
  return plantGeometry(local,origin,rotation);
}

${materialSurface ? materialLighting : `fn landscapeColor(pixel:vec2i,p:vec4f,surface:vec4f)->vec3f {
  let n=surface.xyz;
  let shore=${uniformSurface ? "0." : "select(sandShelf(p.y-seaLevel),0.,surface.w>=8.)"};
  let lightNormal=normalize(n+vec3f(0,.92*shore,0));
  // Sand settles across the shallow risers. Bias their shadow receiver by up to one cell.
  let shadow=sunVisibility(p.xyz+vec3f(0,.125*shore,0),lightNormal);
  var color: vec3f;
  if(surface.w>=8.) {
    let ambient=landscapeAmbient(p.xyz,lightNormal,0.);
    color=leaves[min(${leaves.length-1}u,u32(surface.w)-8u)]*(.86+.21*grain(floor(p.xyz*16.)));
    let sunlight=max(0.,dot(n,frame.sun.xyz));
    let leafSun=solarFilter(p.xyz);
    let translucent=.18*max(0.,dot(-n,frame.sun.xyz));
    color*=(vec3f(.31,.36,.33)+.11*n.y)*ambient*ambientWeather()
      +vec3f(1.48,1.42,.97)*(sunlight+translucent)*shadow*leafSun;
    color=mix(color,vec3f(.035,.076,.085)*ambientWeather(),.12*(1.-sunlight*shadow));
  } else {
    let growthAndShade=vegetationMask(p.xyz);
    let ground=groundColor(p.xyz,n,growthAndShade.g);
    let local=1.-smoothstep(48.,64.,max(abs(p.x-32.),abs(p.z-32.)));
    let ledgeWeight=select(0.,local*smoothstep(.35,1.,p.y-seaLevel),ground.kind==2u);
    let ambient=landscapeAmbient(p.xyz,lightNormal,ledgeWeight);
    color=ground.albedo;
    var lit=vec2f(1);
    if(p.w<1.5) { lit=reconstructLight(pixel,p,surface); }
    let sun= min(shadow,mix(lit.x,max(lit.x,.84*shadow),.72*shore));
    // Keep both sides of the physical boundary on the same irradiance scale.
    // At an open face the existing ambient term includes ground bounce. Inside a
    // recess, its sky contribution depends on which way the receiver faces.
    let shelter=clamp(1.-ambient*lit.y,0.,1.);
    let skyExposure=mix(1.,.36+.55*n.y,ledgeWeight*shelter);
    color*=(${rgb(style.ambientBase)}+${rgb(style.ambientOpen)}*lit.y*skyExposure)*ambient*ambientWeather()
      +${rgb(style.sunTint)}*1.84*max(0.,dot(lightNormal,frame.sun.xyz))*sun*solarFilter(p.xyz);
    let halfVector=normalize(normalize(frame.eye.xyz-p.xyz)+frame.sun.xyz);
    color+=ground.wash*min(lit.x,shadow)*.24*pow(max(0.,dot(n,halfVector)),18.);
    ${uniformSurface || !enabled("wasser") ? "" : `let depth=floodedDepth(p.xyz+n*.002);
    if(depth>0.) {
      let tile=floor(p.xz*2.)*.5;
      let bedPattern=.78*mineralNoise(tile*.13)+.22*mineralNoise(tile*.65);
      let colony=bedPattern+.09*(grain(vec3f(tile,0.))-.5);
      let growth=smoothstep(.44,.60,colony)*smoothstep(.20,.68,depth);
      let rim=(1.-smoothstep(.51,.64,colony))*max(0.,n.y);
      let bedColor=mix(${rgb(style.floorGrowth)},${rgb(style.floorGrowthEdge)},rim);
      color=mix(color,bedColor*(.80+.25*grain(floor(p.xyz*8.))),growth*.95);
      let veins=sin(p.x*5.+sin(p.z*4.))+sin(p.z*6.+p.x*1.3);
      color=color*exp(-depth*${rgb(style.absorption)})+${enabled("lichtmuster")?".10":"0."}*pow(max(0.,1.-abs(veins)),8.);
    }`}
    ${style.emission.some(channel => channel > 0) ? `color+=${rgb(style.emission)};` : ""}
  }
  return color;
}`}

@fragment fn composeLagoon(@builtin(position) coord:vec4f)->@location(0) vec4f {
  let pixel=vec2i(coord.xy);
  let p=textureLoad(positions,pixel,0);
  let ray=lagoonRay(coord.xy);
  if(p.w==0.) { return vec4f(precipitation(airPath(skyColor(ray),ray,1024.),ray,1024.),1); }
  let surface=textureLoad(normals,pixel,0);
  let base=landscapeColor(pixel,p,surface);
  let lit=fogColor(coating(base,p.xyz,surface.xyz,surface.w>=8.),p.xyz);
  let distance=length(p.xyz-frame.eye.xyz);
  return vec4f(precipitation(airPath(lit,ray,distance),ray,distance),1);
}

fn screenReflection(origin:vec3f,direction:vec3f,waterY:f32)->vec4f {
  var previousDistance=0.;
  for(var march=1u;march<=20u;march++) {
    let nextDistance=.25+f32(march)*f32(march)*.12;
    let point=origin+direction*nextDistance;
    let relative=point-frame.eye.xyz;
    let depth=dot(relative,frame.forward.xyz);
    if(depth>0.001) {
      let ndc=vec2f(dot(relative,frame.right.xyz)/(depth*frame.screen.z*frame.screen.w),
        dot(relative,frame.up.xyz)/(depth*frame.screen.z));
      let pixel=vec2i((ndc*vec2f(.5,-.5)+vec2f(.5))*frame.screen.xy);
      if(all(pixel>=vec2i(0)) && all(pixel<vec2i(frame.screen.xy))) {
        let hit=textureLoad(positions,pixel,0);
        let delta=depth-dot(hit.xyz-frame.eye.xyz,frame.forward.xyz);
        if(hit.w>0. && hit.y>=waterY && delta>=0. && delta<1.+(nextDistance-previousDistance)) {
          return vec4f(landscapeColor(pixel,hit,textureLoad(normals,pixel,0)),1.);
        }
      }
    }
    previousDistance=nextDistance;
  }
  return vec4f(0,0,0,0);
}

// Read the ledge between two wet columns. A dry wall never drives a ripple.
fn lowerWater(cell: vec2i, y: i32) -> f32 {
  let mask=textureLoad(waterColumns,cell,0);
  return select(0.,1., !wetCell(mask,y) && (wetCell(mask,y-1) || wetCell(mask,y-2)));
}
@fragment fn lagoonWater(@builtin(position) coord:vec4f)->@location(0) vec4f {
  let ray=lagoonRay(coord.xy);
  let floorPoint=textureLoad(positions,vec2i(coord.xy),0);
  let limit=select(1080.,dot(floorPoint.xyz-frame.eye.xyz,ray)-.0001,floorPoint.w>0.);
  let t=waterHit(ray,limit);
  if(t<=0. || t>=limit){discard;}
  let p=frame.eye.xyz+ray*t;
  let waterY=p.y;
  let waterDepth=select(8.,max(0.,waterY-floorPoint.y),floorPoint.w>0.);
  var stream=vec2f(0);
  if(${!reduced} && frame.eye.w>0. && insideWaterDomain(p.xz)){
    let cell=vec2i(p.xz*8.);
    let y=i32(p.y*8.-.001);
    stream=vec2f(lowerWater(cell+vec2i(1,0),y)-lowerWater(cell-vec2i(1,0),y),
                 lowerWater(cell+vec2i(0,1),y)-lowerWater(cell-vec2i(0,1),y));
  }
  let flow=min(1.,length(stream));
  let breeze=min(1.,length(air.wind.xy)/14.)*air.effects.w;
  let time=flow*frame.eye.w+breeze*air.wind.w*1.8;
  let axis=normalize(air.wind.xy+vec2f(.001,.002));
  let front=dot(axis,p.xz);
  let crosswind=dot(vec2f(-axis.y,axis.x),p.xz);
  let swell=sin(crosswind*.67+.21*time)+.63*sin(front*1.31-crosswind*.83-time*.42);
  let ripple=sin(front*4.8+swell*2.1-.83*time)*(.65+.26*sin(crosswind*1.5+time))
    +.47*sin(front*8.5-crosswind*3.1+swell-time)+.29*sin(4.1*crosswind+1.6*front+.23*time);
  let attenuation=(1.-smoothstep(38.,195.,t))*${enabled("wellen")?"1.":"0."};
  let normal=normalize(vec3f(.026*sin(p.x*3.+p.z*.97-time)*attenuation*(1.+breeze),1,.057*ripple*attenuation*(1.+breeze*1.8)));
  let fresnel=pow(1.-max(0.,dot(-ray,normal)),4.);
  let reflected=reflect(ray,normal);
  ${reduced?`let reflection=ambientWeather()*mix(vec3f(.37,.51,.65),vec3f(.1,.26,.45),clamp(reflected.y,0.,1.));`:`let screen=screenReflection(p+normal*.03,reflected,waterY);
  let reflection=mix(skyColor(reflected),screen.rgb,screen.a*.78);`}
  let depthFade=1.-exp(-.34*waterDepth/max(.30,abs(ray.y)));
  var color=mix(${rgb(style.shallowWater)},${rgb(style.deepWater)},depthFade);
  color=mix(color*ambientWeather(),reflection,${enabled("spiegelung")?".08+.50*fresnel":"0."});
  let glint=pow(max(0.,dot(reflect(ray,normal),frame.sun.xyz)),76.);
  color+=vec3f(.72,.79,.72)*glint*solarFilter(p);
  let coast=1.-smoothstep(.07,.46,waterDepth);
  let shoreGrain=mineralNoise(floor(p.xz*4.)*.2);
  let foam=${enabled("schaum")?"1.":"0."}*(coast*smoothstep(.58,.88,shoreGrain)*.22+
    breeze*smoothstep(1.09,1.51,ripple)*(.14+.55*coast)*attenuation+
    .32*flow*smoothstep(.15,.95,sin(dot(p.xz,stream)*25.-time*9.+shoreGrain*3.)));
  color=mix(color,${srgbColorWGSL(.91,.99,.90)},foam);
  color+=.03*smoothstep(.94,1.30,ripple)*attenuation*(.3+.7*breeze);
  let alpha=clamp(.12+.37*depthFade+.24*fresnel+.63*foam,.12,.98);
  return vec4f(precipitation(airPath(fogColor(color,p),ray,t),ray,t),alpha);
}
`;
}
