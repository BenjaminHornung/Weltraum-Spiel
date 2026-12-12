// One visible top, side and canopy sample per column. Source amounts stay in WASM.
export class RainView {
  wind?:Int16Array;
  tick=0;
  readonly pixels=new Uint32Array(512*512*4);
  revision=0;
  update(films?:Uint32Array){
    if(!films)return;
    for(let i=0;i<films.length;i+=2){
      const key=films[i],normal=key>>>25,y=(key>>>18)&127;
      const slot=(key&262143)*4+(normal===0?0:normal===5?2:1);
      const value=films[i+1];
      if(value || this.pixels[slot]>>>24===y+1)
        this.pixels[slot]=value?value|((y+1)<<24):0;
    }
    this.revision++;
  }
}

export function rainShader(quality:number){
 return /* wgsl */ `
@group(0) @binding(22) var films:texture_2d<u32>;
fn coating(color:vec3f,p:vec3f,n:vec3f,plant:bool)->vec3f {
  if(air.effects.x==0. && air.effects.y==0.){return color;}
  let cell=vec3i(floor((p-n*.021)*8.));
  var wet=0.;var snow=0.;var pool=0.;
  if(all(cell>=vec3i(0)) && all(cell<vec3i(512,128,512))){
    let f=textureLoad(films,cell.xz,0);
    let sample=select(select(f.y,f.x,n.y>.5),f.z,plant);
    let delta=i32(sample>>24u)-cell.y-1;
    if((!plant && delta==0 && n.y>-.5) || (plant && abs(delta)<12)){
      wet=f32(sample&255u)/255.;
      snow=f32((sample>>8u)&255u)/255.;
      pool=f32((sample>>16u)&255u)/255.;
    }
  }else{
    // Exterior follows the weather field, no simulated film outside the core.
    let amount=smoothstep(.0,.18,air.weather.w);
    wet=select(amount,0.,air.wind.z<0.);
    snow=amount-wet;
  }
  let strength=clamp(sqrt(wet)*3.,0.,1.)*air.effects.x;
  let frost=clamp(snow*6.,0.,1.)*max(0.,n.y)*air.effects.y;
  if(strength==0. && frost==0.){return color;}
  let view=normalize(frame.eye.xyz-p);
  let grazing=pow(1.-clamp(dot(view,n),0.,1.),4.);
  let spec=pow(max(0.,dot(reflect(-view,n),frame.sun.xyz)),64.);
  let reflection=(.033+.21*grazing+.32*sqrt(pool))*ambientWeather()+spec*${quality===1?"ambientWeather()":"solarFilter(p)"};
  let soaked=color*(1.-.41*strength)+strength*reflection;
  if(frost==0.){return soaked;}
  let flake=.91+.09*grain(floor(p*8.));
  let ice=flake*vec3f(.83,.90,.98)*(.44*ambientWeather()+.61*solarFilter(p)*sunVisibility(p,n));
  return mix(soaked,ice,frost);
}
fn rainHash(v:vec2f)->f32{
  let h=fract(vec3f(v.xyx)*vec3f(.1031,.1030,.0973));
  let q=h+dot(h,h.yzx+33.33);
  return fract((q.x+q.y)*q.z);
}
fn precipitation(color:vec3f,ray:vec3f,t:f32)->vec3f{
  var result=color;
  let flash=air.strike.w;
  if(flash>0.){
    let delta=air.strike.xyz-frame.eye.xyz;
    let axial=dot(delta.xz,ray.xz)/max(.001,dot(ray.xz,ray.xz));
    let h=axial*ray.y-delta.y;
    let boltPoint=ray.xz*axial-delta.xz;
    let deflect=.31*sin(h*1.6)+.15*sin(h*4.5)+.055*sin(h*13.);
    let side=dot(boltPoint,normalize(vec2f(-ray.z,ray.x)))+deflect;
    let bolt=select(0.,exp(-abs(side)*24.)*6.+.38*exp(-abs(side)*2.),h>=0. && axial>0. && axial<t);
    result+=vec3f(.59,.72,1.)*flash*(bolt+.13+.71*smoothstep(50.,380.,t));
  }
  let rate=air.weather.w*air.effects.z;
  if(rate<=0.){return result;}
  let flakes=air.wind.z<=0.;
  let speed=select(8.5,1.3,flakes);
  let wind=air.wind.xy;
  let shift=vec3f(wind.x,-speed,wind.y);
  let velocity=vec2f(dot(shift,frame.right.xyz),dot(shift,frame.up.xyz));
  let axis=normalize(velocity+vec2f(.001));
  let uv=vec2f(dot(ray,frame.right.xyz),dot(ray,frame.up.xyz))/max(.05,dot(ray,frame.forward.xyz));
  var sum=0.;
  const layers=${quality===1?2:quality===2?4:6};
  for(var i=0;i<layers;i++){
    let d=1.6+f32(i)*3.65;
    if(d>=t){break;}
    let v=(uv*d-velocity*air.wind.w)*select(1.05,1.5,flakes)+f32(i)*.391;
    let q=vec2f(dot(v,vec2f(axis.y,-axis.x)),dot(v,axis));
    let cell=floor(q);
    let seed=rainHash(cell);
    if(seed>sqrt(rate)*.88){continue;}
    let center=vec2f(rainHash(cell+11.),rainHash(cell+17.))*.67+.165;
    let width=max(.004,1.55*d/frame.screen.y);
    let size=select(vec2f(width,.14),vec2f(width*1.7),flakes);
    let shape=length((fract(q)-center)/size);
    if(shape>=1.){continue;}
    let x=frame.eye.xyz+ray*d;
    if(columnTop(x.xz,0)>x.y){continue;}
    sum+=(1.-smoothstep(.24,1.,shape))*select(.32,.85,flakes);
  }
  return mix(result,vec3f(.7,.82,.97)*ambientWeather(),min(sum,1.));
}
`;
}
