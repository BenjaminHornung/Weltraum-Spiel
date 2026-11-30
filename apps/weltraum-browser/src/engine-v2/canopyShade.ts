// Static attenuation of direct sunlight on receivers below the canopy. The texture
// covers the core plus a margin. Its clear border lets the far field fade to sun.
export const canopyOrigin = -96;
export const canopySpan = 256;

export function createCanopyShade(device: GPUDevice,
  groups: readonly { canopy?: { height: number; radius: number }; instances: Float32Array }[], sun: readonly number[]) {
  const size = 512, scale = size / canopySpan;
  // Red holds canopy shade. Green marks the ground immediately around growing plants.
  const shade = new Uint8Array(size * size * 2);
  function stamp(x: number, z: number, radius: number, strength: number, channel = 0) {
    const cx = (x - canopyOrigin)*scale, cz = (z - canopyOrigin)*scale, r = radius*scale;
    for (let row = Math.max(1, Math.floor(cz-r)); row <= Math.min(size-2, Math.ceil(cz+r)); row++) {
      for (let col = Math.max(1, Math.floor(cx-r)); col <= Math.min(size-2, Math.ceil(cx+r)); col++) {
        const dx = (col + 0.5-cx)/r, dz = (row + 0.5-cz)/r;
        const opacity = strength * Math.min(1, Math.max(0, (1-dx*dx-dz*dz)*2.8));
        const index = (col + row*size)*2 + channel;
        shade[index] = Math.max(shade[index], Math.round(255*opacity));
      }
    }
  }
  for (const { canopy, instances } of groups) {
    for (let i = 0; i < instances.length; i += 6) {
      const x = instances[i], z = instances[i+2], s = instances[i+3];
      stamp(x,z,s*(canopy ? 1.2 : 0.66),1,1);
      if (!canopy) continue;
      const height = canopy.height*s;
      const radius = canopy.radius*s;
      stamp(x,z,s*0.85,0.48);
      const cx = x-height*sun[0]/sun[1], cz = z-height*sun[2]/sun[1];
      for (let branch=0; branch<5; branch++) {
        const angle = 1.257*branch + instances[i+4];
        stamp(cx+Math.cos(angle)*radius*.58, cz+Math.sin(angle)*radius*.58, radius*.70, .70);
      }
    }
  }
  const texture = device.createTexture({label:"Vegetation cover and shade",size:[size,size],format:"rg8unorm",
    usage:GPUTextureUsage.TEXTURE_BINDING|GPUTextureUsage.COPY_DST});
  device.queue.writeTexture({texture},shade,{bytesPerRow:size*2},[size,size]);
  return {view:texture.createView(),bytes:shade.byteLength};
}
