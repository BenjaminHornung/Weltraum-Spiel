import type { LagoonTerrain } from "./lagoonTerrain.ts";
import { lagoonCoreMeters, lagoonTileMeters, type RockSpan } from "./lagoonRocks.ts";
import { cellMeters } from "./protocol.ts";

const edge = lagoonTileMeters, extent = 1024, tilesAcross = 2 * extent / edge;
const inCore = (x: number, z: number) => x >= 0 && x < lagoonCoreMeters && z >= 0 && z < lagoonCoreMeters;
const sideFaces = [0, 1, 4, 5];
const emptyColumn: readonly RockSpan[] = [];
export const lagoonLod = [0.125, 0.25, 0.5, 1, 2, 4, 8];
function tileStep(x: number, z: number) {
  const distance = Math.max(0, -x - edge, x - lagoonCoreMeters, -z - edge, z - lagoonCoreMeters);
  if (distance < 8) return .125;
  if (distance < 16) return .25;
  if (distance < 32) return .5;
  if (distance < 64) return 1;
  if (distance < 128) return 2;
  if (distance < 256) return 4;
  return 8;
}

function emitSide(faces: number[], face: number, x: number, z: number, width: number,
  bottom: number, top: number, neighbour: readonly RockSpan[] | undefined) {
  const alongX = face >= 4;
  for (const span of neighbour ?? emptyColumn) {
    if (span.top <= bottom) continue;
    if (span.bottom >= top) break;
    if (span.bottom > bottom) {
      if (alongX) faces.push(x, bottom, z, face, width, span.bottom - bottom);
      else faces.push(x, bottom, z, face, span.bottom - bottom, width);
    }
    bottom = span.top;
    if (bottom >= top) return;
  }
  if (bottom >= top) return;
  if (alongX) faces.push(x, bottom, z, face, width, top - bottom);
  else faces.push(x, bottom, z, face, top - bottom, width);
}

interface TerrainBounds { minX: number; minZ: number; maxX: number; maxZ: number }
export function buildLandscape(terrain: LagoonTerrain, exteriorBase: number, bounds?: TerrainBounds) {
  const tiles = new Array<{ side: number; start: number; rocks: boolean;
    minU: number; maxU: number; minV: number; maxV: number } | undefined>(tilesAcross ** 2);
  let count = 0;
  for (let z = -extent; z < extent; z += edge) {
    for (let x = -extent; x < extent; x += edge) {
      if (bounds && (x >= bounds.maxX || x + edge <= bounds.minX || z >= bounds.maxZ || z + edge <= bounds.minZ)) continue;
      const partial = bounds && (x < bounds.minX || x + edge > bounds.maxX || z < bounds.minZ || z + edge > bounds.maxZ);
      const rocks = !inCore(x, z) && terrain.rockTile(x, z);
      const step = rocks || partial ? cellMeters : tileStep(x,z), side = edge / step;
      const minU = partial ? Math.max(0, (bounds.minX - x) / step) : 0;
      const maxU = partial ? Math.min(side, (bounds.maxX - x) / step) : side;
      const minV = partial ? Math.max(0, (bounds.minZ - z) / step) : 0;
      const maxV = partial ? Math.min(side, (bounds.maxZ - z) / step) : side;
      tiles[(x + extent) / edge + (z + extent) / edge * tilesAcross] = { side, start: count, rocks, minU, maxU, minV, maxV };
      count += side * side;
    }
  }
  const heights = new Float32Array(count);
  const tileAt = (x: number, z: number) => {
    if (Math.min(x,z) < -extent || Math.max(x,z) >= extent) return undefined;
    if (bounds && (x < bounds.minX || x >= bounds.maxX || z < bounds.minZ || z >= bounds.maxZ)) return undefined;
    return tiles[Math.floor((x + extent) / edge) + tilesAcross * Math.floor((z + extent) / edge)];
  };
  for (let i = 0; i < tiles.length; i++) {
    const tile = tiles[i];
    if (!tile) continue;
    const { side, start, minU, maxU, minV, maxV } = tile;
    const x = (i % tilesAcross) * edge - extent, z = Math.floor(i / tilesAcross) * edge - extent;
    if (inCore(x, z)) continue;
    const step = edge / side;
    for (let v = minV; v < maxV; v++) {
      for (let u = minU; u < maxU; u++) {
        const height = terrain.baseHeight(x + (u + .5) * step, z + (v + .5) * step);
        heights[start + u + side * v] = Number.isFinite(height) ? height : exteriorBase;
      }
    }
  }
  function exteriorHeight(x: number, z: number, tile = tileAt(x, z)) {
    if (!tile) return exteriorBase;
    const u = Math.floor(((x + extent) % edge) * tile.side / edge);
    const v = Math.floor(((z + extent) % edge) * tile.side / edge);
    return heights[tile.start + u + tile.side * v];
  }
  function surface(x: number, z: number) {
    if (inCore(x, z)) {
      const center = (value: number) => (Math.floor(value / cellMeters) + .5) * cellMeters;
      return terrain.surface(center(x), center(z));
    }
    const spans = terrain.rockColumn(x, z);
    return spans ? spans[spans.length - 1].top : exteriorHeight(x, z);
  }
  const chunks = new Map<string, { x: number; z: number; halfWidth:number; minY:number; maxY:number; faces: number[] }>();
  for (let i = 0; i < tiles.length; i++) {
    const tile = tiles[i];
    if (!tile) continue;
    const x0 = (i % tilesAcross) * edge - extent, z0 = Math.floor(i / tilesAcross) * edge - extent;
    if (inCore(x0, z0)) continue;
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
    const { side, start, rocks, minU, maxU, minV, maxV } = tile, step = edge / side;
    for (let v = minV; v < maxV; v++) {
      const z = z0 + v * step;
      let rowStart = minU, rowTop = 0;
      for (let u = minU; u < maxU; u++) {
        const x = x0 + u * step, h = heights[start + u + v * side];
        const spans = rocks ? terrain.rockColumn(x + step / 2, z + step / 2) : undefined;
        const first = spans?.[0];
        const attached = first !== undefined && first.bottom === h;
        const groundTop = attached ? first.top : h;
        chunk.maxY=Math.max(chunk.maxY,spans ? spans[spans.length - 1].top : h);
        chunk.minY=Math.min(chunk.minY,h);
        if (u > minU && rowTop !== groundTop) {
          faces.push(x0 + rowStart * step, rowTop, z, 3, step, (u - rowStart) * step);
          rowStart = u;
        }
        rowTop = groundTop;
        if (spans) {
          for (let s = Number(attached); s < spans.length; s++) {
            const { bottom, top } = spans[s];
            faces.push(x, bottom, z, 2, step, step, x, top, z, 3, step, step);
          }
        }
        // Match every finer neighbour along a coarse edge, including the core border.
        for (const face of sideFaces) {
          const alongX = face >= 4;
          const sign = (face & 1) ? 1 : -1;
          const bx = x + (!alongX && sign > 0 ? step : 0);
          const bz = z + (alongX && sign > 0 ? step : 0);
          const sx = alongX ? bx : bx + sign * .01;
          const sz = alongX ? bz + sign * .01 : bz;
          const neighbour = tileAt(sx, sz);
          const strip = Math.min(step, edge / (neighbour?.side ?? 1));
          for (let offset = 0; offset < step; offset += strip) {
            const nx = sx + (alongX ? offset + strip / 2 : 0), nz = sz + (alongX ? 0 : offset + strip / 2);
            // A later cut on the core side can expose the complete outer column.
            const below = inCore(nx, nz) ? 0 : exteriorHeight(nx, nz, neighbour);
            const neighbourSpans = neighbour?.rocks ? terrain.rockColumn(nx, nz) : undefined;
            const fx = alongX ? bx + offset : bx, fz = alongX ? bz : bz + offset;
            if (groundTop > below) emitSide(faces, face, fx, fz, strip, below, groundTop, neighbourSpans);
            if (spans) {
              for (let s = Number(attached); s < spans.length; s++) {
                const { bottom, top } = spans[s];
                if (top > below) emitSide(faces, face, fx, fz, strip, Math.max(bottom, below), top, neighbourSpans);
              }
            }
          }
        }
      }
      faces.push(x0 + rowStart * step, rowTop, z, 3, step, (maxU - rowStart) * step);
    }
  }
  // Keep the side in the integer part. The fractional byte identifies the
  // generated material at the face centre, including on coarser LOD steps.
  if (terrain.materialAt) for (const {faces} of chunks.values()) {
    for(let i=0;i<faces.length;i+=6) {
      const axis=faces[i+3]>>1, p=[faces[i],faces[i+1],faces[i+2]];
      p[axis]+=faces[i+3]&1 ? -.002 : .002;
      p[(axis+1)%3]+=faces[i+4]/2;
      p[(axis+2)%3]+=faces[i+5]/2;
      faces[i+3]+=(terrain.materialAt(p[0],p[1],p[2]) ?? 0)/256;
    }
  }
  function placementSurface(x: number, z: number) {
    const tile = tileAt(x, z);
    if (!tile) return exteriorBase;
    const tx = Math.floor(x / edge) * edge, tz = Math.floor(z / edge) * edge;
    const partial = tile.minU !== 0 || tile.maxU !== tile.side || tile.minV !== 0 || tile.maxV !== tile.side;
    const step = partial || inCore(x, z) || terrain.placementRockTile(tx, tz) ? cellMeters : tileStep(tx, tz);
    const center = (value: number) => (Math.floor(value / step) + .5) * step;
    return terrain.placementSurface(center(x), center(z));
  }
  return { chunks, surface, placementSurface };
}
