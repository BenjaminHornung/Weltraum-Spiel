// Binary contract shared by the mesh builder and WGSL. Heights are eighths of a metre.
export const tileSize = 16;
export const tilesAcross = 128;
export const worldHalf = tileSize * tilesAcross / 2;
export const spansPerColumn = 8;
export const sight = 1000;
export const eye = [0, 28, -12] as const;
export const pitch = -0.17;
export const editX = -8;
export const editZ = 4;
const editSize = 2;

type Span = { low: number; high: number; material: number };
type Tile = { x: number; z: number; side: number; offset: number; maximum: number };
const unpack = (word: number): Span => ({
  low: word & 4095, high: (word >>> 12) & 4095, material: word >>> 24,
});
const pack = ({ low, high, material }: Span) => low | (high << 12) | (material << 24);
const stepOf = (tile: Tile) => tileSize / tile.side;

function hash(x: number, z: number): number {
  let n = Math.imul(x, 1597334677) ^ Math.imul(z, 3812015801);
  n = Math.imul(n ^ (n >>> 16), 2246822519);
  return ((n ^ (n >>> 13)) >>> 0) / 4294967296;
}

function noise(x: number, z: number, scale: number): number {
  const ix = Math.floor(x / scale), iz = Math.floor(z / scale);
  const fx = x / scale - ix, fz = z / scale - iz;
  const sx = fx * fx * (3 - 2 * fx), sz = fz * fz * (3 - 2 * fz);
  const upper = hash(ix, iz) * (1 - sx) + hash(ix + 1, iz) * sx;
  const lower = hash(ix, iz + 1) * (1 - sx) + hash(ix + 1, iz + 1) * sx;
  return upper * (1 - sz) + lower * sz;
}

function heightAt(x: number, z: number): number {
  const riverX = 38 * Math.sin(z / 94) + 10;
  const width = 14 + 36 * Math.exp(-(((z - 57) / 45) ** 2));
  const bank = Math.min(1, Math.max(0, (Math.abs(x - riverX) - width) / 36));
  const hills = 17 * noise(x, z, 57) + 54 * noise(x, z, 215);
  const mesa = 74 * Math.exp(-(((x + 155) / 95) ** 2 + ((z - 260) / 106) ** 2))
    + 122 * Math.exp(-(((x - 194) / 160) ** 2 + ((z - 471) / 115) ** 2));
  const terraces = 4 + Math.floor((8 + hills + mesa - 26) / 2.25) * 2.25;
  const bed = 4 + 5 * noise(x, z, 27) + 1.25 * noise(x, z, 9);
  const foothill = 14 * Math.exp(-(((x + 19) / 27) ** 2 + ((z + 5) / 30) ** 2));
  // The back ridge crosses the 1 km cutoff, so the camera exercises the far LOD.
  const ridge = 232 * Math.exp(-(((x - 12) / 174) ** 2 + ((z - 1000) / 82) ** 2));
  return Math.max(2, bed + bank * (terraces + 8 * noise(x, z, 14)) + foothill + ridge);
}

function lodSide(x: number, z: number): number {
  const range = Math.max(Math.abs(x + 8), Math.abs(z + 8));
  if (range <= 16) return 128;
  if (range <= 48) return 32;
  if (range <= 112) return 16;
  if (range <= 240) return 8;
  if (range <= 496) return 4;
  return 2;
}

const plantTemplates = [
  { trunk: .28, height: 5.0, crown: 2.7, thickness: 1.6, material: 5 },
  { trunk: .24, height: 4.1, crown: 1.65, thickness: 2.5, material: 6 },
  { trunk: .16, height: 2.2, crown: 1.3, thickness: 1.35, material: 7 },
] as const;

export function createScene() {
  const tiles: Tile[] = [];
  let columns = 0;
  for (let z = -worldHalf; z < worldHalf; z += tileSize) {
    for (let x = -worldHalf; x < worldHalf; x += tileSize) {
      const side = lodSide(x, z);
      tiles.push({ x, z, side, offset: columns * spansPerColumn, maximum: 0 });
      columns += side ** 2;
    }
  }
  const words = new Uint32Array(columns * spansPerColumn);
  const tileAt = (x: number, z: number) => {
    if (x < -worldHalf || x >= worldHalf || z < -worldHalf || z >= worldHalf) return undefined;
    return tiles[Math.floor((z + worldHalf) / tileSize) * tilesAcross + Math.floor((x + worldHalf) / tileSize)];
  };
  const columnAt = (tile: Tile, x: number, z: number) => tile.offset +
    (Math.floor((z - tile.z) / stepOf(tile)) * tile.side + Math.floor((x - tile.x) / stepOf(tile))) * spansPerColumn;

  function setPlantSpan(column: number, low: number, high: number, material: number) {
    low = Math.max(low, unpack(words[column]).high);
    if (high <= low) return;
    // Canopy takes precedence at overlap. Maintain sorted, disjoint runs.
    const old: Span[] = [];
    for (let slot = 1; slot < spansPerColumn - 1 && words[column + slot]; slot++) {
      const previous = unpack(words[column + slot]);
      if (previous.high <= low || previous.low >= high) old.push(previous);
      else {
        if (previous.low < low) old.push({ ...previous, high: low });
        if (previous.high > high) old.push({ ...previous, low: high });
      }
    }
    old.push({ low, high, material });
    old.sort((a, b) => a.low - b.low);
    if (old.length > spansPerColumn - 2) throw new Error("Plant column exceeds span capacity");
    for (let slot = 1; slot < spansPerColumn - 1; slot++) {
      words[column + slot] = old[slot - 1] ? pack(old[slot - 1]) : 0;
    }
  }

  for (const tile of tiles) {
    const step = stepOf(tile);
    for (let iz = 0; iz < tile.side; iz++) {
      for (let ix = 0; ix < tile.side; ix++) {
        const x = tile.x + (ix + .5) * step, z = tile.z + (iz + .5) * step;
        const high = Math.max(1, Math.floor(heightAt(x, z) / step)) * step * 8;
        const material = high < 12 * 8 ? 1 : (noise(x, z, 13) > .33 ? 2 : 3);
        words[tile.offset + (iz * tile.side + ix) * spansPerColumn] = pack({ low: 0, high, material });
        tile.maximum = Math.max(tile.maximum, high);
      }
    }
  }

  let planted = 0;
  for (let attempt = 1; planted < 5000; attempt++) {
    const x = (hash(attempt, 19) - .5) * 1060;
    const z = hash(attempt, 23) * 951 - 10;
    if (heightAt(x, z) < 12 || (x > -13 && x < -2 && z < 12)) continue;
    if (hash(attempt, 29) > .35 + .65 * noise(x, z, 70)) continue;
    const sourceTile = tileAt(x, z)!;
    const template = plantTemplates[Math.floor(hash(attempt, 31) * plantTemplates.length)];
    const floor = unpack(words[columnAt(sourceTile, x, z)]).high / 8;
    const crownTop = floor + template.height + template.thickness * .42;
    const radius = template.crown;
    for (let tz = Math.floor((z - radius) / tileSize); tz <= Math.floor((z + radius) / tileSize); tz++) {
      for (let tx = Math.floor((x - radius) / tileSize); tx <= Math.floor((x + radius) / tileSize); tx++) {
        const tile = tileAt(tx * tileSize, tz * tileSize)!;
        const step = stepOf(tile);
        const minX = Math.max(0, Math.floor((x - radius - tile.x) / step));
        const maxX = Math.min(tile.side - 1, Math.floor((x + radius - tile.x) / step));
        const minZ = Math.max(0, Math.floor((z - radius - tile.z) / step));
        const maxZ = Math.min(tile.side - 1, Math.floor((z + radius - tile.z) / step));
        for (let iz = minZ; iz <= maxZ; iz++) {
          for (let ix = minX; ix <= maxX; ix++) {
            const dx = Math.max(0, Math.abs(tile.x + (ix + .5) * step - x) - (step > .5 ? step / 2 : 0));
            const dz = Math.max(0, Math.abs(tile.z + (iz + .5) * step - z) - (step > .5 ? step / 2 : 0));
            const column = tile.offset + (iz * tile.side + ix) * spansPerColumn;
            if (dx < template.trunk && dz < template.trunk) {
              setPlantSpan(column, floor * 8, Math.ceil((floor + template.height) / step) * step * 8, 4);
            }
            const edge = Math.hypot(dx, dz) / radius;
            if (edge >= 1) continue;
            const shape = Math.sqrt(1 - edge ** 2);
            const ragged = step <= .25 ? hash(ix + attempt * 773, iz) * .30 : 0;
            const low = Math.floor((floor + template.height - template.thickness * shape) / step) * step * 8;
            const high = Math.ceil((crownTop - (1 - shape) * template.thickness - ragged) / step) * step * 8;
            setPlantSpan(column, low, high, template.material);
            tile.maximum = Math.max(tile.maximum, high);
          }
        }
      }
    }
    planted++;
  }

  const editTile = tileAt(editX, editZ)!;
  const editStep = stepOf(editTile);
  let editBottom = 0;
  for (let z = editZ; z < editZ + editSize; z += editStep) {
    for (let x = editX; x < editX + editSize; x += editStep) {
      editBottom = Math.max(editBottom, unpack(words[columnAt(editTile, x, z)]).high);
    }
  }
  editTile.maximum = Math.max(editTile.maximum, editBottom + editSize * 8);
  const headers = Uint32Array.from(tiles.flatMap(tile => [tile.offset, tile.side, tile.maximum, 0]));

  function edit(visible: boolean) {
    for (let z = editZ; z < editZ + editSize; z += editStep) {
      for (let x = editX; x < editX + editSize; x += editStep) {
        const column = columnAt(editTile, x, z);
        words[column + spansPerColumn - 1] = visible
          ? pack({ low: editBottom, high: editBottom + editSize * 8, material: 8 }) : 0;
      }
    }
  }

  return {
    tiles, words, headers, tileAt, columnAt, edit, editTile, planted,
    editCenter: [editX + editSize / 2, editBottom / 8 + editSize / 2, editZ + editSize / 2],
  };
}

export function meshTiles(scene: ReturnType<typeof createScene>, tiles: readonly Tile[]) {
  // Each face holds origin XYZ, extents U/V and a packed normal/material.
  const segments: Float32Array[] = [];
  let floatCount = 0;
  const read = (column: number) => {
    const spans: Span[] = [];
    for (let slot = 0; slot < spansPerColumn; slot++) {
      if (scene.words[column + slot]) spans.push(unpack(scene.words[column + slot]));
    }
    return spans;
  };
  for (const tile of tiles) {
    const step = stepOf(tile);
    const faces: number[] = [];
    const emit = (x: number, y: number, z: number, u: number, v: number, normal: number, material: number) =>
      faces.push(x, y, z, u, v, normal + 8 * material);
    // Merge horizontal faces along each row when height and material match.
    const top = new Map<number, { x: number; width: number }>();
    for (let iz = 0; iz < tile.side; iz++) {
      const z = tile.z + iz * step;
      top.clear();
      for (let ix = 0; ix < tile.side; ix++) {
        const x = tile.x + ix * step;
        const spans = read(scene.columnAt(tile, x, z));
        for (const span of spans) {
          if (span.low && !spans.some(other => other.high === span.low)) {
            emit(x, span.low / 8, z, step, step, 2, span.material);
          }
          if (!spans.some(other => other.low === span.high)) {
            const key = span.high * 16 + span.material;
            const previous = top.get(key);
            if (previous && previous.x + previous.width === x) previous.width += step;
            else {
              if (previous) emit(previous.x, span.high / 8, z, previous.width, step, 3, span.material);
              top.set(key, { x, width: step });
            }
          }
        }
        for (const [dx, dz, face] of [[-1, 0, 0], [1, 0, 1], [0, -1, 4], [0, 1, 5]]) {
          const edgeX = x + (dx === 1 ? step : 0), edgeZ = z + (dz === 1 ? step : 0);
          const outsideX = dx ? edgeX + dx * .01 : x + step / 2;
          const outsideZ = dz ? edgeZ + dz * .01 : z + step / 2;
          const adjacent = scene.tileAt(outsideX, outsideZ);
          const strip = adjacent ? Math.min(step, stepOf(adjacent)) : step;
          for (let start = 0; start < step; start += strip) {
            const neighbor = adjacent
              ? read(scene.columnAt(adjacent, dx ? outsideX : x + start + strip / 2, dz ? outsideZ : z + start + strip / 2)) : [];
            for (const span of spans) {
              let exposed = span.low;
              const side = (low: number, high: number) =>
                emit(edgeX + (dz ? start : 0), low / 8, edgeZ + (dx ? start : 0), strip, (high - low) / 8, face, span.material);
              for (const hidden of neighbor) {
                if (hidden.high <= exposed || hidden.low >= span.high) continue;
                if (hidden.low > exposed) side(exposed, hidden.low);
                exposed = Math.max(exposed, hidden.high);
              }
              if (exposed < span.high) side(exposed, span.high);
            }
          }
        }
      }
      for (const [key, face] of top) emit(face.x, Math.floor(key / 16) / 8, z, face.width, step, 3, key % 16);
    }
    const segment = Float32Array.from(faces);
    segments.push(segment);
    floatCount += segment.length;
  }
  const result = new Float32Array(floatCount);
  let offset = 0;
  for (const segment of segments) {
    result.set(segment, offset);
    offset += segment.length;
  }
  return result;
}
