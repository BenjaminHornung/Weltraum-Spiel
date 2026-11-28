export type Vec3 = [number, number, number];
type Bounds = { minimum: Vec3; maximum: Vec3 };
type Brick = { coordinate: Vec3; cells: Uint8Array };
type Face = { center: Vec3; axis: number; normal: Vec3; material: number };

export const cellSize = 0.125;
const brickSide = 16;
const coarseSide = 4;
const brickWords = 128;
const faceAxes: Vec3[] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];
export const aoRadius = 1.5;
export const shadowRange = 64;
export const rayBias = 0.003;
export const sun = normalize([-0.90, 0.27, -0.34]);
export const eye: Vec3 = [13, 8.6, 20];
const forward = normalize(subtract([0, 1.05, -1.4], eye));
const right = normalize(cross(forward, [0, 1, 0]));
const up = cross(right, forward);
export const camera = { eye, forward, right, up, tangent: Math.tan(47 * Math.PI / 360) };
export const shadowProbeCenter: Vec3 = [6.6, 0, 4.63];

const yaw = 32 * Math.PI / 180;
const roll = 18 * Math.PI / 180;
export const bodyPosition: Vec3 = [4.4, 1.08, -0.9];
export const bodyAxes: Vec3[] = [
  [Math.cos(yaw) * Math.cos(roll), Math.sin(roll), -Math.sin(yaw) * Math.cos(roll)],
  [-Math.cos(yaw) * Math.sin(roll), Math.cos(roll), Math.sin(yaw) * Math.sin(roll)],
  [Math.sin(yaw), 0, Math.cos(yaw)],
];

function add(a: Vec3, b: Vec3): Vec3 { return [a[0] + b[0], a[1] + b[1], a[2] + b[2]]; }
export function subtract(a: Vec3, b: Vec3): Vec3 { return [a[0] - b[0], a[1] - b[1], a[2] - b[2]]; }
function scale(v: Vec3, s: number): Vec3 { return [v[0] * s, v[1] * s, v[2] * s]; }
export function dot(a: Vec3, b: Vec3): number { return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]; }
function cross(a: Vec3, b: Vec3): Vec3 {
  return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
}
function normalize(v: Vec3): Vec3 { return scale(v, 1 / Math.hypot(...v)); }
function rotate(v: Vec3): Vec3 {
  return add(add(scale(bodyAxes[0], v[0]), scale(bodyAxes[1], v[1])), scale(bodyAxes[2], v[2]));
}

function linear(x: number, y: number, z: number, size: Vec3) {
  return x + size[0] * (y + size[1] * z);
}

class Grid {
  origin: Vec3;
  dimensions: Vec3;
  brickDimensions: Vec3;
  coarseDimensions: Vec3;
  bricks = new Map<number, Brick>();

  constructor(origin: Vec3, dimensions: Vec3) {
    this.origin = origin;
    this.dimensions = dimensions;
    this.brickDimensions = scale(dimensions, 1 / brickSide);
    this.coarseDimensions = scale(this.brickDimensions, 1 / coarseSide);
  }

  key(x: number, y: number, z: number) {
    if (x < 0 || y < 0 || z < 0 || x >= this.brickDimensions[0] || y >= this.brickDimensions[1] || z >= this.brickDimensions[2]) return -1;
    return linear(x, y, z, this.brickDimensions);
  }

  material(x: number, y: number, z: number) {
    const brick = this.bricks.get(this.key(x >> 4, y >> 4, z >> 4));
    return brick?.cells[(x & 15) + 16 * ((y & 15) + 16 * (z & 15))] ?? 0;
  }

  fill(minimum: Vec3, maximum: Vec3, material: number) {
    const min = scale(subtract(minimum, this.origin), 1 / cellSize);
    const max = scale(subtract(maximum, this.origin), 1 / cellSize);
    for (let z = min[2]; z < max[2]; z++) {
      for (let y = min[1]; y < max[1]; y++) {
        for (let x = min[0]; x < max[0]; x++) {
          const coordinate: Vec3 = [x >> 4, y >> 4, z >> 4];
          const key = this.key(...coordinate);
          if (key < 0) throw new Error("Voxel outside the scene");
          let brick = this.bricks.get(key);
          if (!brick) {
            if (!material) continue;
            brick = { coordinate, cells: new Uint8Array(brickSide ** 3) };
            this.bricks.set(key, brick);
          }
          brick.cells[(x & 15) + 16 * ((y & 15) + 16 * (z & 15))] = material;
        }
      }
    }
    if (!material) {
      for (const [key, brick] of this.bricks) {
        if (!brick.cells.some(cell => cell !== 0)) this.bricks.delete(key);
      }
    }
  }
}

function pack(grid: Grid, base: number) {
  const coarseCount = grid.coarseDimensions.reduce((volume, side) => volume * side, 1);
  const brickCount = grid.brickDimensions.reduce((volume, side) => volume * side, 1);
  const directory = base + coarseCount;
  const words = new Uint32Array(coarseCount + brickCount + grid.bricks.size * brickWords);
  let data = coarseCount + brickCount;
  for (const [key, brick] of grid.bricks) {
    const coarse = scale(brick.coordinate, 1 / coarseSide).map(Math.floor) as Vec3;
    words[linear(...coarse, grid.coarseDimensions)]++;
    words[coarseCount + key] = base + data;
    for (let cell = 0; cell < brick.cells.length; cell++) {
      if (brick.cells[cell]) words[data + (cell >> 5)] |= 1 << (cell & 31);
    }
    data += brickWords;
  }
  return { words, base, directory, origin: grid.origin, dimensions: grid.dimensions };
}

const edit: Bounds = { minimum: [-4, 2, 0], maximum: [-2, 4, 2] };

export function createScene() {
  const world = new Grid([-16, -2, -16], [256, 128, 256]);
  world.fill([-13, -0.5, -13], [13, 0, 13], 1);
  // Basalt ledge with a 5.75 × 2.75 × 4.75 m chamber and an unsupported roof lip.
  world.fill([-10, 0, -8.5], [-2, 4, -2.5], 2);
  world.fill([-9, 0, -7.25], [-3.25, 2.75, -2.5], 0);
  world.fill([-10.25, 2.75, -3.25], [-1.75, 3.5, -1.5], 2);
  world.fill([-9.25, 3.5, -7.75], [-2.25, 4.375, -3.25], 3);
  world.fill([-8.25, 4, -7], [-3.125, 4.875, -4.5], 2);
  world.fill([-10.5, 0, -4], [-9.625, 0.75, -1.875], 2);
  world.fill([-3.875, 0, 0.125], [-2.125, 2, 1.875], 2);
  world.fill(edit.minimum, edit.maximum, 3);
  world.fill([-0.5, 0, -3.625], [0.875, 3, -2], 2);
  world.fill([7.5, 0, -7.5], [11.75, 1.25, -3.5], 2);
  world.fill([8.375, 1.25, -7], [11.75, 2.25, -5.25], 2);
  world.fill([-12, 0, 4.25], [-9.375, 0.625, 8], 3);
  world.fill([-11.5, 0.625, 5.25], [-9.75, 1.25, 7.5], 2);
  world.fill([9.125, 0, 8.5], [11.625, 0.375, 10.625], 3);
  for (const [x, z] of [[-8, 8], [-5, 9], [2, 10], [10, 6], [-1, -10], [4, -9], [12, -6]]) {
    world.fill([x, 0, z], [x + 0.625, 0.375, z + 0.5], 2);
  }

  const body = new Grid([-4, -4, -4], [64, 64, 64]);
  body.fill([-1.75, -0.625, -0.75], [1.75, 0.625, 0.75], 4);
  body.fill([-1.25, 0.625, -0.625], [0.875, 1.125, 0.625], 5);
  body.fill([-0.5, -0.5, 0.75], [1.5, 0.125, 1.25], 5);
  body.fill([-1.75, -0.5, -1.25], [-0.5, 0.375, -0.75], 5);
  body.fill([-0.875, 0.125, 0.75], [-0.5, 0.5, 1], 5);

  const worldLayout = pack(world, 0);
  const bodyLayout = pack(body, worldLayout.words.length);
  const words = new Uint32Array(worldLayout.words.length + bodyLayout.words.length);
  words.set(worldLayout.words);
  words.set(bodyLayout.words, bodyLayout.base);
  const editBrick = scale(subtract(edit.minimum, world.origin), 1 / (brickSide * cellSize));
  const editKey = world.key(...editBrick);
  const original = world.bricks.get(editKey)!;
  if (original.cells.some(cell => cell !== 3)) throw new Error("The edit must be exactly one solid brick");
  const coarseEdit = scale(editBrick, 1 / coarseSide).map(Math.floor) as Vec3;
  const coarseIndex = linear(...coarseEdit, world.coarseDimensions);
  const directoryIndex = worldLayout.directory + editKey;
  const originalCount = words[coarseIndex];
  const originalOffset = words[directoryIndex];

  const editedKeys = new Set([editKey, ...faceAxes.map(offset => world.key(...add(editBrick, offset)))]);
  const faces: Face[] = [];
  const knownFaces = new Map<number, number>();

  function mesh(grid: Grid, movingBody: boolean, selected: (key: number) => boolean) {
    const ids: number[] = [];
    for (const [key, brick] of grid.bricks) {
      if (!selected(key)) continue;
      for (let index = 0; index < brick.cells.length; index++) {
        const material = brick.cells[index];
        if (!material) continue;
        const x = brick.coordinate[0] * brickSide + (index & 15);
        const y = brick.coordinate[1] * brickSide + ((index >> 4) & 15);
        const z = brick.coordinate[2] * brickSide + (index >> 8);
        for (let axis = 0; axis < faceAxes.length; axis++) {
          const normal = faceAxes[axis];
          if (grid.material(x + normal[0], y + normal[1], z + normal[2])) continue;
          const faceKey = linear(x, y, z, grid.dimensions) * 6 + axis + (movingBody ? 100_000_000 : 0);
          let id = knownFaces.get(faceKey);
          if (id === undefined) {
            const localCenter = add(grid.origin, scale(add([x + 0.5, y + 0.5, z + 0.5], scale(normal, 0.5)), cellSize));
            const center = movingBody ? add(bodyPosition, rotate(localCenter)) : localCenter;
            const worldNormal = movingBody ? rotate(normal) : normal;
            id = faces.length;
            knownFaces.set(faceKey, id);
            faces.push({ center, axis: axis + (movingBody ? 6 : 0), normal: worldNormal, material });
          }
          ids.push(id);
        }
      }
    }
    return Uint32Array.from(ids);
  }

  function updateBrick(present: boolean) {
    if (present) world.bricks.set(editKey, original);
    else world.bricks.delete(editKey);
    return {
      bounds: edit,
      count: present ? originalCount : originalCount - 1,
      offset: present ? originalOffset : 0,
      mesh: mesh(world, false, key => editedKeys.has(key)),
    };
  }

  const staticMesh = mesh(world, false, key => !editedKeys.has(key));
  const bodyMesh = mesh(body, true, () => true);
  const before = updateBrick(true);
  const after = updateBrick(false);
  updateBrick(true);
  const faceData = new Float32Array(faces.length * 8);
  faces.forEach(({ center, axis, normal, material }, index) => {
    faceData.set([...center, axis, ...normal, material], index * 8);
  });

  function invalidatedFaces(bounds: Bounds, activeMesh: Uint32Array, previousMesh: Uint32Array, sunDirection: Vec3) {
    const previous = new Set(previousMesh);
    const affected: number[] = [];
    for (const group of [staticMesh, bodyMesh, activeMesh]) {
      for (const id of group) {
        const { center } = faces[id];
        // Enclose every point on the face, including a rotated face and the normal bias.
        const pad = Math.SQRT2 * cellSize / 2 + rayBias + 0.0001;
        let entry = 0, exit = shadowRange, distanceSquared = 0;
        for (let axis = 0; axis < 3; axis++) {
          const low = bounds.minimum[axis] - center[axis] - pad;
          const high = bounds.maximum[axis] - center[axis] + pad;
          distanceSquared += Math.max(low, -high, 0) ** 2;
          const direction = sunDirection[axis];
          if (direction === 0) {
            if (low > 0 || high < 0) exit = -1;
          } else {
            const a = low / direction, b = high / direction;
            entry = Math.max(entry, Math.min(a, b));
            exit = Math.min(exit, Math.max(a, b));
          }
        }
        const newlyExposed = group === activeMesh && !previous.has(id);
        if (newlyExposed || entry <= exit || distanceSquared <= aoRadius ** 2) affected.push(id);
      }
    }
    return Uint32Array.from(affected);
  }

  return {
    words, worldLayout, bodyLayout, faceData, staticMesh, bodyMesh, before,
    editCapacity: Math.max(before.mesh.byteLength, after.mesh.byteLength),
    updateBrick, invalidatedFaces, coarseIndex, directoryIndex,
    worldBricks: world.bricks.size, bodyBricks: body.bricks.size,
    worldSize: scale(world.dimensions, cellSize),
  };
}
