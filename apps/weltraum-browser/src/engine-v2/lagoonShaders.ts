import type { BiomeAppearance } from "./biomeAppearance";
import { landscapeShadowSampling, shadowCoordinates } from "./landscapeShadows";
import { canopyOrigin, canopySpan } from "./canopyShade";

export function landscapeShader(style: BiomeAppearance, reduced: boolean) {
  const rgb = (values: readonly number[]) => `vec3f(${values.join(",")})`;
  return /* wgsl */ `
${shadowCoordinates}
${landscapeShadowSampling(reduced)}
@group(0) @binding(11) var dome: texture_2d<f32>;
@group(0) @binding(12) var domeSampler: sampler;
@group(0) @binding(13) var canopy: texture_2d<f32>;
const seaLevel = ${style.waterLevel.toFixed(3)};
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
fn skyColor(dir: vec3f) -> vec3f {
  let uv = vec2f(atan2(dir.z,dir.x)*.15915494+.5, clamp(dir.y,0.002,.998));
  return textureSampleLevel(dome,domeSampler,uv,0).rgb;
}
fn fogColor(color:vec3f, point:vec3f) -> vec3f {
  let d=length(point-frame.eye.xyz);
  let luminance = dot(color,vec3f(.2126,.7152,.0722));
  let graded = max(vec3f(0),mix(vec3f(luminance),color,1.12));
  return mix(graded,${rgb(style.haze)},1-exp(-max(0.,d-f32(${style.hazeStart}))*${style.hazeDensity}));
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
struct GroundSurface { albedo:vec3f, wash:f32, kind:u32 }
fn groundColor(point:vec3f,n:vec3f, planted: f32) -> GroundSurface {
  let position=point-n*.002;
  let cell=floor(position*8);
  let grit=grain(cell);
  let broad=sin(point.x*.40+sin(point.z*.27))*sin(point.z*.6+point.x*.13);
  let beds=sin(point.y*9.0+sin(point.z*.32)+sin(point.x*.17));
  let height=point.y-seaLevel;
  let wetness=1.-smoothstep(0.,.32,height);
  let sand=mix(${rgb(style.sand)},${rgb(style.wetSand)},wetness)*(.94+.085*grit);
  let site=mineralNoise(floor(point.xz*2.)*.075);
  let upward=max(0.,n.y);
  let seam=1.-smoothstep(.07,.26,abs(beds));
  let mineralTint=mix(${rgb(style.stoneFace)},${rgb(style.stoneTop)},upward);
  let inclusions=smoothstep(.68,.96,grit)*(.16+.18*site);
  let rock=mix(mineralTint,${rgb(style.mineralGrain)},inclusions)
    *(.96+.09*beds+.08*broad+.12*(grit-.5)-.31*seam*(1.-.6*upward));
  // Low sand accumulates on gentle ground. Rock continues down into the wash
  // at exposed headlands, including the sides of detached blocks.
  let exposure=height + (site-.5)*2.2 + .23*broad + (1.-upward)*1.05;
  let stone=smoothstep(.42,.76,exposure);
  let wash=stone*(1.-smoothstep(.10,.76,height)) * smoothstep(-.9,-.25,height);
  let mineral=mix(mix(sand,rock,stone),${rgb(style.wetStone)}*(.84+.13*beds+.13*grit),wash);
  let cover=upward*smoothstep(.32,.67,.72*planted+.48*site+(grit-.5)*.25)
    *smoothstep(.62,1.65,height);
  let sod=mix(${rgb(style.highland)},${rgb(style.grassTips)},.14+.52*grit)*(.88+.17*broad);
  let substrate=select(1u,2u,stone>.5);
  let kind=select(select(substrate,3u,cover*.91>.5),4u,wash>.5);
  return GroundSurface(mix(mineral,sod,cover*.91),wash,kind);

}
const leaves=array<vec3f,${style.foliage.length}>(${style.foliage.map(rgb).join(",")});

struct PlantVertexOutput {
  @builtin(position) @invariant clip: vec4f,
  @location(0) point: vec3f,
  @location(1) @interpolate(flat) normal: vec3f,
  @location(2) @interpolate(flat) body: f32,
}

fn plantGeometry(local:vec4f,origin:vec4f,rotation:vec2f)->PlantVertexOutput {
  let axis=u32(local.w)%8u;
  var n=vec3f(0);
  n[axis/2u]=select(-1.,1.,axis%2u==1u);
  // Fractional face codes mark the two inclined, double-sided groundcover cards.
  if(fract(local.w)>.25){ n=normalize(vec3f(n.x,.5*(n.x-n.z),n.z)); }
  let c=rotation.x; let s=rotation.y;
  let p=origin.xyz+origin.w*vec3f(c*local.x-s*local.z,local.y,s*local.x+c*local.z);
  let rel=p-frame.eye.xyz; let depth=dot(rel,frame.forward.xyz);
  let clip=vec4f(dot(rel,frame.right.xyz)/(frame.screen.z*frame.screen.w),
    dot(rel,frame.up.xyz)/frame.screen.z,depth*1.0000714-.08,depth);
  return PlantVertexOutput(clip,p,vec3f(c*n.x-s*n.z,n.y,s*n.x+c*n.z),8.+floor(local.w/8.));
}

@vertex fn plantVertex(@location(0) local:vec4f,@location(1) origin:vec4f,@location(2) rotation:vec2f)->PlantVertexOutput {
  return plantGeometry(local,origin,rotation);
}

@fragment fn composeLagoon(@builtin(position) coord:vec4f)->@location(0) vec4f {
  let pixel=vec2i(coord.xy);
  let p=textureLoad(positions,pixel,0);
  if(p.w==0.) { return vec4f(skyColor(lagoonRay(coord.xy)),1); }
  let surface=textureLoad(normals,pixel,0);
  let n=surface.xyz;
  let shadow=sunVisibility(p.xyz,n);
  let ambient=landscapeAmbient(p.xyz,n);
  var color: vec3f;
  if(surface.w>=8.) {
    color=leaves[min(${style.foliage.length-1}u,u32(surface.w)-8u)]*(.86+.21*grain(floor(p.xyz*16.)));
    let sunlight=max(0.,dot(n,frame.sun.xyz));
    color*=(vec3f(.40,.48,.52)+.19*n.y)*ambient+vec3f(.77,.69,.49)*sunlight*shadow;
  } else {
    let growthAndShade=vegetationMask(p.xyz);
    let ground=groundColor(p.xyz,n,growthAndShade.g);
    color=ground.albedo;
    var lit=vec2f(1);
    if(p.w<1.5) { lit=upsample(pixel,p,n); }
    // Keep both sides of the physical boundary on the same irradiance scale.
    color*=(${rgb(style.ambientBase)}+${rgb(style.ambientOpen)}*lit.y)*ambient
      +${rgb(style.sunTint)}*max(0.,dot(n,frame.sun.xyz))*min(lit.x,shadow);
    let halfVector=normalize(normalize(frame.eye.xyz-p.xyz)+frame.sun.xyz);
    color+=ground.wash*min(lit.x,shadow)*.24*pow(max(0.,dot(n,halfVector)),18.);
    if(p.y<seaLevel) {
      let depth=seaLevel-p.y;
      let tile=floor(p.xz*2.)*.5;
      let bedPattern=.78*mineralNoise(tile*.13)+.22*mineralNoise(tile*.65);
      let colony=bedPattern+.09*(grain(vec3f(tile,0.))-.5);
      let growth=smoothstep(.44,.60,colony)*smoothstep(.20,.68,depth);
      let rim=(1.-smoothstep(.51,.64,colony))*max(0.,n.y);
      let bedColor=mix(${rgb(style.floorGrowth)},${rgb(style.floorGrowthEdge)},rim);
      color=mix(color,bedColor*(.80+.25*grain(floor(p.xyz*8.))),growth*.95);
      let veins=sin(p.x*5.+sin(p.z*4.))+sin(p.z*6.+p.x*1.3);
      color=color*exp(-depth*${rgb(style.absorption)})+.10*pow(max(0.,1.-abs(veins)),8.);
    }
  }
  return vec4f(fogColor(color,p.xyz),1);
}

@fragment fn lagoonWater(@builtin(position) coord:vec4f)->@location(0) vec4f {
  let ray=lagoonRay(coord.xy);
  let waterY=seaLevel;
  if(abs(ray.y)<.00001){discard;}
  let t=(waterY-frame.eye.y)/ray.y;
  if(t<=0. || t>1080.){discard;}
  let p=frame.eye.xyz+ray*t;
  let floorPoint=textureLoad(positions,vec2i(coord.xy),0);
  // Opaque surfaces win the tie at the water plane, within raster precision.
  if(floorPoint.w>0. && (floorPoint.y-waterY)*sign(ray.y)<=.0001){discard;}
  let waterDepth=select(8.,max(0.,waterY-floorPoint.y),floorPoint.w>0.);
  let time=frame.eye.w;
  let ripple=sin(p.z*4.8 + sin(p.x*2.3+.37*time)*1.8+.8*time) +
    .52*sin(p.z*8.5-p.x*1.7-time);
  let attenuation=1.-smoothstep(38.,195.,t);
  let normal=normalize(vec3f(.026*sin(p.x*3.+p.z*.97-time)*attenuation,1,.057*ripple*attenuation));
  let fresnel=pow(1.-max(0.,dot(-ray,normal)),4.);
  let reflection=skyColor(reflect(ray,normal));
  let depthFade=1.-exp(-.34*waterDepth/max(.30,abs(ray.y)));
  var color=mix(${rgb(style.shallowWater)},${rgb(style.deepWater)},depthFade);
  color=mix(color,reflection, .045+.42*fresnel);
  let glint=pow(max(0.,dot(reflect(ray,normal),frame.sun.xyz)),76.);
  color+=vec3f(.72,.79,.72)*glint;
  let coast=1.-smoothstep(.09,.48,waterDepth);
  let lace=.5+.5*sin(33.*waterDepth+3.*ripple+sin(p.x*8.));
  let foam=coast*smoothstep(.26,.78,lace)*(.48+.52*coast);
  color=mix(color,vec3f(.91,.99,.90),foam);
  color+=.035*smoothstep(.97,1.30,ripple)*attenuation;
  let alpha=clamp(.15+.46*depthFade+.24*fresnel+.63*foam,.15,.98);
  return vec4f(fogColor(color,p),alpha);
}
`;
}
