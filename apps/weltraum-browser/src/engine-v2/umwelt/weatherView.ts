// The numeric targets are explicit diagnostic commands, in the same units as W3 + temperature.
const presets = {
  klar:[0,1700,0,0,0,0,0,2050],
  heiter:[3650,1320,0,550,180,60,0,1950],
  wolken:[6200,950,0,850,360,110,0,1700],
  regen:[9600,640,14500,3500,580,140,1100,1250],
  gewitter:[10000,460,37000,2900,1080,-350,9700,1750],
  nebel:[7800,520,0,9700,32,14,0,840],
  wind:[7400,920,0,1300,1470,520,0,1680],
  staubwind:[2100,2300,0,220,1470,520,0,3650],
  schnee:[9500,820,8500,2500,260,100,0,-580],
};

export function weatherOptions(params:URLSearchParams,site:number) {
  const name=params.get("wetter") ?? "auto";
  if(name!=="auto" && !Object.hasOwn(presets,name)) throw Error("Unbekannte Wetterlage");
  const hour=Number(params.get("uhr") ?? 8.5);
  const speed=Number(params.get("zeitraffer") ?? 1);
  if (!(hour>=0 && hour<24) || !Number.isInteger(speed) || speed<0 || speed>3600)
    throw Error("Uhrzeit oder Zeitraffer außerhalb des Bereichs");
  const profile=name==="schnee" || params.get("klima")==="kalt" ? 1 : site===2 ? 2 : 0;
  // Day 91 is near the temperate annual mean. A full minute of pre-roll
  // lets a weather command be active even at midnight.
  const start=(profile===1?1:91)*86400+Math.round(hour*3600);
  const command=name==="auto" ? undefined : [0,start*60-3600,3600,60*86400*30,3600,
    3200,3200,1600000,1600000,8200,1,0,1,0,...presets[name as keyof typeof presets]];
  return {start,speed,profile,command};
}

export type WeatherReport={time:number; values:number[]};
export class WeatherView {
  readonly sky=new Uint8Array(64*64*4);
  readonly state=new Float32Array(24);
  private lastStrike=-100;
  revision=0;
  minute=-1;
  sun=[0,1,0];
  private lastTime?:number;
  constructor(private readonly layer:boolean,private readonly seed:number,params:URLSearchParams) {
    this.state.set(["naesse","schnee","niederschlag","wellen"].map(k=>Number(params.get(k)!=="0")),20);
  }
  storm(tick:number,v:number[],event:number[]){
    this.state.set([v[4]*.01,v[5]*.01,v[7],tick/60],12);
    if(event.length){
      this.lastStrike=event[0];
      this.state.set([(event[1]+.5)*.125,event[2]*.125,(event[3]+.5)*.125],16);
    }
    const age=tick-this.lastStrike;
    this.state[19]=age<=10?Math.exp(-age*.32)+(age===5?.42:0):0;
  }
  update({time,values:v}:WeatherReport,clouds?:Int32Array) {
    if(clouds) {
      for(let i=0;i<clouds.length;i+=4) {
        this.sky[i]=Math.round(255*clouds[i]/10000);
        this.sky[i+1]=Math.round(255*clouds[i+1]/3000);
        this.sky[i+2]=Math.round(255*clouds[i+2]/60000);
        this.sky[i+3]=Math.round(255*clouds[i+3]/10000);
      }
      this.revision++;
    }
    const minute=Math.floor(time/3600)%1440;
    const theta=(minute-360)*Math.PI/720;
    const elevation=Math.sin(theta);
    if(minute!==this.minute) {
      this.minute=minute;
      const x=Math.cos(theta),y=Math.max(.065,elevation*.88),z=-.31*elevation;
      const length=Math.hypot(x,y,z);
      this.sun=[x/length,y/length,z/length];
    }
    const dt=(time-(this.lastTime ?? time))/6000;
    this.lastTime=time;
    // Same upper-level advection as Wetterfeld_3. Near-ground wind is separate.
    this.state.set([this.state[0]+300*dt,this.state[1]+90*dt,v[1],this.layer?1:0,
      v[0]/10000,v[3]/10000,v[6]/10000,v[2]/60000,
      Math.min(1,Math.max(0,(elevation+.065)*6)),Math.min(1,Math.max(0,(.58-elevation)*2.1)),
      1,this.seed%8191]);
  }
}
