// Optical depth along a ray through the local cloud deck. Project the same
// field from terrain receivers for direct-light transmission.
export function cloudShader(reduced:boolean) {
  return /* wgsl */ `
struct Atmosphere { motion:vec4f, weather:vec4f, light:vec4f, wind:vec4f, strike:vec4f, effects:vec4f }
@group(0) @binding(19) var skyGrid:texture_2d<f32>;
@group(0) @binding(20) var<uniform> air:Atmosphere;
fn weatherAt(xz:vec2f)->vec4f {
  let uv=clamp((xz-32.)/25600.+32.5/64.,vec2f(.008),vec2f(.992));
  return textureSampleLevel(skyGrid,domeSampler,uv,0);
}
fn cloudCover(xz:vec2f,cover:f32)->f32 {
  let q=(xz-air.motion.xy)*.0019+air.light.w*.31;
  let bank=.52*mineralNoise(q)+.27*mineralNoise(q*2.7)+.15*mineralNoise(q*7.1)+.06*mineralNoise(q*17.);
  return smoothstep(0.,.26,cover)*smoothstep(.72,1.04,bank+.42*cover+.46*cover*cover);
}
fn solarFilter(p:vec3f)->vec3f {
  if(air.light.z<.5){return vec3f(1);}
  let warm=mix(vec3f(1),vec3f(1.75,1.01,.44),air.light.y);
  let ray=frame.sun.xz/frame.sun.y;
  let base=weatherAt(p.xz+(air.motion.z-p.y)*ray).g*3000.;
  let xz=p.xz+(base+132.-p.y)*ray;
  let conditions=weatherAt(xz);
  let shade=air.motion.w*cloudCover(xz,conditions.r);
  let fog=smoothstep(.22,.96,frame.up.w);
  return mix(warm,vec3f(.32,.36,.41),fog)*air.light.x*(1.-shade*(.69+.22*conditions.a));
}
fn skyWeather(ray:vec3f)->vec3f {
  let day=air.light.x;
  let warmth=air.light.y*(1.-smoothstep(.22,.96,frame.up.w));
  let sun=max(0.,dot(frame.sun.xyz,ray));
  let horizon=mix(vec3f(.61,.79,.92),vec3f(1.36,.71,.43),warmth);
  let blue=mix(vec3f(.09,.37,.82),vec3f(.24,.42,.71),warmth);
  let gradient=mix(horizon,blue,smoothstep(.01,.29,ray.y));
  let glow=(pow(sun,18.)*.64+pow(sun,750.)*1.1+smoothstep(.99992,.99998,sun)*6.);
  let storm=max(smoothstep(.03,.33,air.weather.w),smoothstep(.59,.87,air.weather.x)*.83);
  let deck=ray.xz/max(.09,ray.y+.09)*2.1-air.motion.xy*.002;
  let mass=.57*mineralNoise(deck)+.27*mineralNoise(deck*3.1)+.16*mineralNoise(deck*11.);
  let low=mix(vec3f(.085,.124,.18),vec3f(.51,.58,.64),smoothstep(.15,.83,mass));
  let sky=mix(vec3f(.007,.013,.039),mix(gradient+glow*vec3f(1.1,.84,.48),low,storm),day);
  if(air.motion.w<.5 || ray.y<=.012){return sky;}
  let slope=ray.xz/max(.03,ray.y);
  let start=frame.eye.xz+slope*(air.motion.z-frame.eye.y);
  let column=weatherAt(start);
  let base=column.g*3000.;
  let range=base/ray.y;
  let fade=1.-smoothstep(7800.,12100.,range);
  if(fade<=0. || column.r<.015){return sky;}
  var transmission=1.;
  var scattering=vec3f(0);
  let thickness=180.+220.*column.r+320.*column.a;
  const samples=${reduced?5:12};
  let segment=thickness/(f32(samples)*ray.y);
  let scale=select(16.,32.,range>3100.);
  for(var i=0;i<samples;i++){
    let h=(f32(i)+.5)/f32(samples);
    let pos=frame.eye.xz+slope*(base-frame.eye.y+h*thickness);
    let xz=floor((pos-air.motion.xy)/scale)*scale+air.motion.xy;
    let bank=cloudCover(xz+h*vec2f(89.,36.),column.r);
    let shape=bank-.73*pow(abs(2.*h-1.),2.)+.19*(mineralNoise((xz-air.motion.xy)*.018+h*2.)-.5);
    let density=smoothstep(.04,.51,shape);
    let tr=exp(-density*segment*.023);
    let incidence=.38+.63*h+.39*(1.-bank)+.53*pow(sun,8.);
    let shade=mix(vec3f(.37,.48,.65),vec3f(1.38,1.42,1.46),smoothstep(.39,1.03,incidence));
    let cloud=mix(vec3f(.014,.019,.032),shade*mix(vec3f(1.),vec3f(1.58,.95,.62),warmth),day);
    scattering+=transmission*(1.-tr)*cloud*(1.-.64*column.a-.31*column.b+air.strike.w*1.4);
    transmission*=tr;
    if(transmission<.008){break;}
  }
  let depth=mix(1.,.51+.65*mass,storm);
  return mix(sky,scattering*depth+transmission*sky,fade);
}
fn ambientWeather()->vec3f {
  if(air.light.z<.5){return vec3f(1);}
  let warmth=air.light.y*(1.-smoothstep(.22,.96,frame.up.w));
  return mix(vec3f(.06,.095,.16),mix(vec3f(1),vec3f(.95,.74,.66),warmth),air.light.x)
     *(1.-.35*air.weather.z-.28*smoothstep(.04,.31,air.weather.w));
}
`;
}
