type SurfaceHeight = (x: number, z: number) => number;

// The 8 m tiles share the same origin as the core's 0.125 m cells.
const edge = 8, extent = 1024, tilesAcross = 2 * extent / edge;
export const lagoonLod = [0.125, 0.25, 0.5, 1, 2, 4, 8];
function tileStep(x: number, z: number) {
  const distance = Math.max(0, -x - edge, x - 64, -z - edge, z - 64);
  if (distance < 8) return .125;
  if (distance < 16) return .25;
  if (distance < 32) return .5;
  if (distance < 64) return 1;
  if (distance < 128) return 2;
  if (distance < 256) return 4;
  return 8;
}

export function buildLandscape(heightAt: SurfaceHeight, exteriorBase: number) {
  const tiles = new Array<{ side: number; start: number }>(tilesAcross ** 2);
  let count = 0;
  for (let z = -extent; z < extent; z += edge) {
    for (let x = -extent; x < extent; x += edge) {
      const side = edge / tileStep(x,z);
      tiles[(x + extent) / edge + (z + extent) / edge * tilesAcross] = { side, start: count };
      count += side * side;
    }
  }
  const heights = new Float32Array(count);
  const tileAt = (x: number, z: number) => {
    if (Math.min(x,z) < -extent || Math.max(x,z) >= extent) return undefined;
    return tiles[Math.floor((x + extent) / edge) + tilesAcross * Math.floor((z + extent) / edge)];
  };
  for (let i = 0; i < tiles.length; i++) {
    const { side, start } = tiles[i];
    const x = (i % tilesAcross) * edge - extent, z = Math.floor(i / tilesAcross) * edge - extent;
    if (x >= 0 && x < 64 && z >= 0 && z < 64) continue;
    const step = edge / side;
    for (let v = 0; v < side; v++) {
      for (let u = 0; u < side; u++) {
        heights[start + u + side * v] = heightAt(x + (u + .5) * step, z + (v + .5) * step);
      }
    }
  }
  function surface(x: number, z: number) {
    if (x >= 0 && x < 64 && z >= 0 && z < 64) {
      return heightAt((Math.floor(x * 8) + .5) / 8, (Math.floor(z * 8) + .5) / 8);
    }
    const tile = tileAt(x,z);
    if (!tile) return exteriorBase;
    const u = Math.floor(((x + extent) % edge) * tile.side / edge);
    const v = Math.floor(((z + extent) % edge) * tile.side / edge);
    return heights[tile.start + u + tile.side * v];
  }
  const chunks = new Map<string, { x: number; z: number; halfWidth:number; minY:number; maxY:number; faces: number[] }>();
  for (let i = 0; i < tiles.length; i++) {
    const x0 = (i % tilesAcross) * edge - extent, z0 = Math.floor(i / tilesAcross) * edge - extent;
    if (x0 >= 0 && x0 < 64 && z0 >= 0 && z0 < 64) continue;
    // Split the high-resolution collar into small culling units, without changing any faces.
    const width = x0>=-128 && x0<128 && z0>=-128 && z0<128 ? 16 : 128;
    const cx = Math.floor(x0/width), cz = Math.floor(z0/width);
    const id = [width,cx,cz].join(",");
    let chunk = chunks.get(id);
    if (!chunk) {
      chunk = { x:(cx+.5)*width, z:(cz+.5)*width, halfWidth:width*.5, minY:Math.min(0,exteriorBase), maxY:0, faces:[] };
      chunks.set(id, chunk);
    }
    const faces = chunk.faces;
    const { side, start } = tiles[i], step = edge / side;
    for (let v = 0; v < side; v++) {
      const z = z0 + v * step;
      let rowStart = 0;
      for (let u = 0; u < side; u++) {
        const x = x0 + u * step, h = heights[start + u + v * side];
        chunk.maxY=Math.max(chunk.maxY,h);
        chunk.minY=Math.min(chunk.minY,h);
        if (u + 1 === side || heights[start + u + 1 + v * side] !== h) {
          faces.push(x0 + rowStart * step, h, z, 3, step, (u - rowStart + 1) * step);
          rowStart = u + 1;
        }
        // Match every finer neighbour along a coarse edge, including the core border.
        for (const face of [0, 1, 4, 5]) {
          const alongX = face >= 4;
          const sign = (face & 1) ? 1 : -1;
          const bx = x + (!alongX && sign > 0 ? step : 0);
          const bz = z + (alongX && sign > 0 ? step : 0);
          const sx = alongX ? bx : bx + sign * .01;
          const sz = alongX ? bz + sign * .01 : bz;
          const strip = Math.min(step, edge / (tileAt(sx, sz)?.side ?? 1));
          for (let offset = 0; offset < step; offset += strip) {
            const nx = sx + (alongX ? offset + strip / 2 : 0), nz = sz + (alongX ? 0 : offset + strip / 2);
            // A later cut on the core side can expose the complete outer column.
            const below = nx >= 0 && nx < 64 && nz >= 0 && nz < 64 ? 0 : surface(nx,nz);
            if (h <= below) continue;
            if (alongX) faces.push(bx + offset, below, bz, face, strip, h - below);
            else faces.push(bx, below, bz + offset, face, h - below, strip);
          }
        }
      }
    }
  }
  return { chunks, surface };
}
