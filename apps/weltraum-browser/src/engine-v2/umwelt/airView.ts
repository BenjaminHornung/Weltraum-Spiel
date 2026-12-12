// Layout follows the solver, x + 128 y + 4096 z. No filtering across walls.
export class AirView {
  readonly field=new Uint8Array(128*32*128*4);
  revision=0;
  fog=0;
  suspended=false;
  constructor(readonly mist:boolean,readonly smoke:boolean,readonly dust:boolean){}
  update(mist:number,mask:Uint8Array|undefined,gas:Uint32Array|undefined,balance:number[]) {
    this.fog=this.mist ? mist/10000 : 0;
    if(mask){
      for(let i=0;i<mask.length;i++)this.field[4*i]=mask[i];
      this.revision++;
    }
    this.suspended=(this.smoke && balance[0]>0) || (this.dust && balance[1]>0) || (this.mist && balance[2]>0);
    if(gas && (this.mist || this.smoke || this.dust)){
      for(let j=0;j<gas.length;j+=2){
        const i=gas[j]*4,value=gas[j+1];
        this.field[i+1]=this.smoke ? value : 0;
        this.field[i+2]=this.dust ? value>>>8 : 0;
        this.field[i+3]=value>>>16;
      }
      this.revision++;
    }
  }
}

export function airShader(landscape:boolean,reduced:boolean,quality=reduced?1:3){
  return /* wgsl */ `
@group(0) @binding(21) var airCells:texture_3d<f32>;
fn airPath(color:vec3f,ray:vec3f,distance:f32)->vec3f {
  let fog=smoothstep(.22,.96,frame.up.w);
  if(fog==0. && frame.forward.w==0.){return color;}
  let light=${landscape?"ambientWeather()":"vec3f(1)"};
  let scatter=light*vec3f(.54,.65,.82);
  let forward=pow(max(0.,dot(ray,frame.sun.xyz)),7.);
  let eye=frame.eye.xyz;
  let inv=vec3f(1)/select(ray,vec3f(.000001),abs(ray)<vec3f(.000001));
  let a=-eye*inv;
  let b=(vec3f(64,16,64)-eye)*inv;
  let lo=min(a,b);let hi=max(a,b);
  let begin=clamp(max(lo.x,max(lo.y,lo.z)),0.,distance);
  let end=clamp(min(hi.x,min(hi.y,hi.z)),begin,distance);
  let span=end-begin;
  var sum=vec3f(0);
  var through=1.;
  // Integrate over the full segment with fewer samples for smooth mist.
  // Preserve finer sampling for sharp local gas fronts.
  let samples=select(i32(ceil(mix(${reduced?"3.":"5."},${quality===1?"7.":quality===2?"13.":"20."},sqrt(fog)))),${quality===1?8:quality===2?18:28},frame.forward.w>0.);
  let count=clamp(i32(ceil(span*2.)),1,samples);
  let ds=span/f32(count);
  if(ds>0.){
    for(var i=0;i<count;i++){
      let p=eye+ray*(begin+(f32(i)+.5)*ds);
      let gas=textureLoad(airCells,vec3i(p*2.),0);
      let valley=exp(-max(0.,p.y-${landscape?"seaLevel":"0."})*.155);
      let local=smoothstep(0.,19.,length(p-eye));
      let mist=gas.r*fog*(.012+.022*valley)*(.24+.76*local)*(1.-gas.a);
      let soot=gas.g*1.7;
      let dust=gas.b*.63;
      let extinction=mist+soot+dust;
      if(extinction<.000001){continue;}
      let tr=exp(-extinction*ds);
      let direct=${landscape&&!reduced?"sunVisibility(p,vec3f(0,1,0))*air.light.x":"gas.r"};
      let ambient=${landscape&&!reduced?"select(.37,1.,columnTop(p.xz,0)<p.y+.25)":"gas.r"};
      let shade=.56*ambient+direct*(.28+.28*forward);
      let source=(mist*scatter+soot*light*vec3f(.19,.21,.23)+dust*light*vec3f(.7,.54,.36))/extinction;
      sum+=through*(1.-tr)*shade*source;
      through*=tr;
      if(through<.01){break;}
    }
  }
  // Integrate the exponential altitude profile on the exterior ray segments.
  let slope=ray.y*.043;
  let height=exp(-.043*max(0.,eye.y-3.));
  let toEnd=exp(-slope*min(1024.,distance));
  let delta=1.-exp(-slope*begin)+exp(-slope*end)-toEnd;
  let far=select(height*delta/select(slope,1.,abs(slope)<.00001),height*(distance-span),abs(slope)<.00001);
  let haze=exp(-fog*.024*clamp(far,0.,1024.));
  return sum+through*mix(scatter*(.79+.18*forward),color,haze);
}
`;
}
