import { DataUtils } from "three";
import type { BiomeAppearance } from "./biomeAppearance";

function cloudCorner(x: number,z: number,seed: number) {
  let h = Math.imul(x, 0x9e3779b1) ^ Math.imul(z, 0x85ebca6b) ^ seed;
  h = Math.imul(h ^ (h>>>16),0x7feb352d);
  return ((h^(h>>>15))>>>0)/4294967296;
}
function noise(x:number,z:number, seed:number) {
  const ix=Math.floor(x), iz=Math.floor(z);
  let u=x-ix,v=z-iz;
  u=u*u*(3-2*u); v=v*v*(3-2*v);
  const a=cloudCorner(ix,iz,seed),b=cloudCorner(ix+1,iz,seed);
  const c=cloudCorner(ix,iz+1,seed),d=cloudCorner(ix+1,iz+1,seed);
  return (a+(b-a)*u)*(1-v)+(c+(d-c)*u)*v;
}
const clamp = (n:number) => Math.max(0,Math.min(1,n));

// The panorama maps longitude horizontally and the sine of elevation vertically.
// Groups wrap at the meridian. Each bank has a shared condensation level with
// overlapping towers above it. The height and light direction on each lobe give
// a bright rim and a shaded base when the cloud is seen against the sun.
export function lagoonSky(device:GPUDevice, seed:number, appearance: BiomeAppearance) {
  const {sun, sky} = appearance;
  const width=2048, height=512;
  const radiance=new Float32Array(width*height*3);
  const front=new Float32Array(width*height);
  for(let y=0;y<height;y++) {
    const elevation=(y+.5)/height;
    const from = elevation < .075 ? sky.horizon : elevation < .20 ? sky.low : sky.middle;
    const to = elevation < .075 ? sky.low : elevation < .20 ? sky.middle : sky.high;
    const t = clamp(elevation < .075 ? elevation/.075 : elevation < .20 ? (elevation-.075)/.125 : (elevation-.20)/.20);
    const base = from.map((value,c)=>value + (to[c]-value)*t);
    for(let x=0;x<width;x++) {
      const angle=((x+.5)/width-.5)*Math.PI*2;
      const radial=Math.sqrt(1-elevation*elevation);
      const horizontal=Math.cos(angle)*radial, forward=Math.sin(angle)*radial;
      const glow=Math.pow(Math.max(0,sun[0]*horizontal+sun[1]*elevation+sun[2]*forward),20)*appearance.sunGlow;
      const offset=(x+y*width)*3;
      for (let c=0;c<3;c++) radiance[offset+c]=base[c]+glow;
    }
  }

  let state=seed>>>0;
  function random() {
    state=(Math.imul(state,1664525)+1013904223)>>>0;
    return state/4294967296;
  }

  function billow(cx:number,cy:number,rx:number,ry:number,base:number,depth:number,haze:number) {
    const x0=Math.floor(cx-rx*1.16), x1=Math.ceil(cx+rx*1.16);
    const y0=Math.max(0,Math.floor(base-4),Math.floor(cy-ry*1.12));
    const y1=Math.min(height-1,Math.ceil(cy+ry*1.12));
    for(let y=y0;y<=y1;y++) for(let x=x0;x<=x1;x++) {
      const ix=(x%width+width)%width;
      const nx=(x+.5-cx)/rx, ny=(y+.5-cy)/ry;
      const baseNoise=noise(ix*.067,y*.075,seed);
      const turbulence = .51*(baseNoise-.5) + .23*(noise(ix*.17,y*.18,seed+7)-.5)
        + .10*(noise(ix*.42,y*.44,seed+39)-.5);
      const ripple=turbulence;
      const radius=1-nx*nx-ny*ny+ripple;
      if(radius<=0) continue;
      const bottom=clamp((y-base+1.5+ry*.27*turbulence)/Math.max(2,ry*.15));
      if(bottom<=0) continue;
      const nz=Math.sqrt(radius);
      const z=depth+nz*rx*.7;
      const address=y*width+ix;
      if(z<front[address]) continue;
      front[address]=z;
      const alpha=clamp(radius*Math.min(rx,ry)*.70)*bottom;
      const incident=clamp(.39-.26*nx+.43*ny+.29*nz+turbulence*.59);
      const light=Math.pow(incident,1.65)*(.52+.48*clamp((y-base)/(ry*.82)));
      const from = light < .56 ? sky.cloudShade : sky.cloudBody;
      const to = light < .56 ? sky.cloudBody : sky.cloudLit;
      const t = light < .56 ? light/.56 : (light-.56)/.44;
      const colors = from.map((value,c)=>(value+(to[c]-value)*t)*(1-haze)+sky.horizon[c]*haze);
      const offset=address*3;
      for(let c=0;c<3;c++) radiance[offset+c]=radiance[offset+c]*(1-alpha)+colors[c]*alpha;
    }
  }

  for(let layer=0;layer<3;layer++) {
    const count=Math.round([27,13,7][layer]*appearance.cloudCover), spacing=width/count;
    for(let bank=0;bank<count;bank++) {
      const center=(bank+.12+.70*random())*spacing;
      const base=height*([.012,.042,.14][layer]+random()*[.024,.062,.15][layer]);
      const span=spacing*(.20+.22*random());
      const tall=height*[.045,.103,.15][layer]*(.65+.56*random());
      const depth=1+layer*width+random()*spacing;
      const haze=[.52,.22,.04][layer];
      const lobes=6+Math.floor(6*random());
      for(let j=0;j<lobes;j++) {
        const t=(2*j/(lobes-1))-1;
        const envelope=.30+.70*Math.sqrt(1-t*t);
        const ry=tall*envelope*(.29+.32*random());
        const rx=span*(.19+.19*random());
        const x=center+t*span*.84, y=base+ry*(.39+.37*random());
        billow(x,y,rx,ry,base,depth,haze);
        for(let tip=0;tip<5;tip++) {
          const a=Math.PI*(.05+.90*random());
          billow(x+Math.cos(a)*rx*.74,y+Math.sin(a)*ry*.70,rx*(.21+.26*random()),
            ry*(.19+.27*random()),base,depth+rx*.11,haze);
        }
      }
    }
  }
  const pixels=new Uint16Array(width*height*4);
  const opaque=DataUtils.toHalfFloat(1);
  for(let i=0, j=0;i<radiance.length;i+=3,j+=4) {
    pixels[j]=DataUtils.toHalfFloat(radiance[i]);
    pixels[j+1]=DataUtils.toHalfFloat(radiance[i+1]);
    pixels[j+2]=DataUtils.toHalfFloat(radiance[i+2]);
    pixels[j+3]=opaque;
  }
  const texture=device.createTexture({label:"Lagoon cloud dome",size:[width,height],format:"rgba16float",
    usage:GPUTextureUsage.TEXTURE_BINDING|GPUTextureUsage.COPY_DST});
  device.queue.writeTexture({texture},pixels,{bytesPerRow:width*8},[width,height]);
  return { view:texture.createView(), bytes:pixels.byteLength,
    sampler:device.createSampler({addressModeU:"repeat",addressModeV:"clamp-to-edge",magFilter:"linear",minFilter:"linear"}) };
}
