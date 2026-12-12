// Static exports store a face and palette index in the integer part of w.
// Use its spare fractional bits for the centre of each rigid horizontal band.
export function windBands(input:Float32Array,step:number){
  const packed:number[]=[];
  for(let i=0;i<input.length;i+=24){
    let bottom=Infinity,top=-Infinity;
    for(let j=i+1;j<i+24;j+=4){
      bottom=Math.min(input[j],bottom);
      top=Math.max(input[j],top);
    }
    const count=Math.max(1,Math.ceil((top-bottom)/step));
    for(let k=0;k<count;k++){
      const lo=bottom+k*step,hi=Math.min(lo+step,top);
      const y=top===bottom?top-(input[i+3]%8===3?.001:0):(lo+hi)*.5;
      const band=Math.max(0,Math.floor(y/step)*step);
      for(let j=i;j<i+24;j+=4){
        packed.push(input[j],input[j+1]===bottom?lo:hi,input[j+2],input[j+3]+Math.min(15.875,band)/16);
      }
    }
  }
  return new Float32Array(packed);
}

// Instance orientation is always a quarter turn. The fractional part carries
// signed, unrounded bending slope, leaving the vertex shader one grid rounding.
export const windPosition=/* wgsl */ `
fn plantPoint(local:vec4f,origin:vec4f,rot:vec2f)->vec3f{
  let axis=round(rot);
  let y=fract(local.w)*16.;
  let offset=round((rot-axis)*y*32.)/32.;
  return origin.xyz+origin.w*vec3f(axis.x*local.x-axis.y*local.z+offset.x,local.y,axis.y*local.x+axis.x*local.z+offset.y);
}
`;
