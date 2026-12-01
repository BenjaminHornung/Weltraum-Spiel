import { blockSize, cellMeters } from "./protocol";
import { brickCount, coarseCount, terrainBricks } from "./voxelLighting";

const sharedShader = /* wgsl */ `
struct Frame {
  eye: vec4f,
  right: vec4f,
  up: vec4f,
  forward: vec4f,
  screen: vec4f, // width, height, tangent, aspect
  sun: vec4f,
  control: vec4f, // phase, history mode (reset, reuse, check surfaces), body count, invalidation count
}
struct Object {
  origin: vec4f,
  rotation: vec4f,
}
struct BoundsNode {
  low: vec3f,
  escape: u32,
  high: vec3f,
  item: u32,
}
struct Body {
  origin: vec4f,
  rotation: vec4f,
  gridMin: vec4f,
  grid: vec4u, // size in cells, bitfield offset in words
}
@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var positions: texture_2d<f32>;
@group(0) @binding(2) var normals: texture_2d<f32>;
@group(0) @binding(4) var<storage, read> terrain: array<u32>;
@group(0) @binding(5) var<storage, read> bodies: array<Body>;
@group(0) @binding(6) var<storage, read> bodyVoxels: array<u32>;
@group(0) @binding(7) var<storage, read> invalidated: array<BoundsNode>;
@group(0) @binding(8) var oldPositions: texture_2d<f32>;
@group(0) @binding(9) var oldNormals: texture_2d<f32>;
@group(0) @binding(10) var<storage, read> bodyBounds: array<BoundsNode>;
@group(1) @binding(0) var<uniform> object: Object;

override lagoonMode: bool = false;
override reuseStableLight: bool = false;
override lightStride: i32 = 2;
override traceBodies: bool = true;
override traceTerrain: bool = true;
override rejectDirtyHistory: bool = true;

const pitch = ${cellMeters};
const aoRadius = 1.5;
const shadowRange = 64.0;
const rayBias = 0.003;
const innerNode = 0xffffffffu;
const terrainSize = vec3u(${terrainBricks.map(size => size * blockSize).join(", ")});

struct Vertex {
  @builtin(position) clip: vec4f,
  @location(0) point: vec3f,
  @location(1) @interpolate(flat) normal: vec3f,
  @location(2) @interpolate(flat) body: f32,
}

fn rotate(v: vec3f, q: vec4f) -> vec3f {
  let twice = 2.0 * cross(q.xyz, v);
  return v + q.w * twice + cross(q.xyz, twice);
}

fn faceVertex(index: u32, origin: vec4f, size: vec2f) -> Vertex {
  let corners = array<vec2f, 6>(
    vec2f(0, 0), vec2f(1, 0), vec2f(0, 1), vec2f(0, 1), vec2f(1, 0), vec2f(1, 1));
  let axis = u32(origin.w) / 2u;
  let positive = u32(origin.w) % 2u == 1u;
  let uv = corners[select(5u - index, index, positive)] * size;
  var point = origin.xyz;
  point[(axis + 1u) % 3u] += uv.x;
  point[(axis + 2u) % 3u] += uv.y;
  var normal = vec3f(0);
  normal[axis] = select(-1.0, 1.0, positive);
  return Vertex(vec4f(0), rotate(point, object.rotation) + object.origin.xyz,
    rotate(normal, object.rotation), object.origin.w);
}

@vertex fn meshVertex(@builtin(vertex_index) index: u32, @location(0) origin: vec4f, @location(1) size: vec2f) -> Vertex {
  var vertex = faceVertex(index, origin, size);
  let relative = vertex.point - frame.eye.xyz;
  let z = dot(relative, frame.forward.xyz);
  vertex.clip = vec4f(dot(relative, frame.right.xyz) / (frame.screen.z * frame.screen.w),
    dot(relative, frame.up.xyz) / frame.screen.z, z * select(1.0005, 1.0000714, lagoonMode) - 0.08, z);
  return vertex;
}

struct Surface {
  @location(0) position: vec4f,
  @location(1) normal: vec4f,
}

@fragment fn meshFragment(vertex: Vertex) -> Surface {
  let layer = select(select(1.0, 2.0, vertex.body >= 2.0), 3.0, vertex.body >= 8.0);
  return Surface(vec4f(vertex.point, layer), vec4f(vertex.normal, vertex.body));
}

@vertex fn fullScreen(@builtin(vertex_index) index: u32) -> @builtin(position) vec4f {
  let vertices = array<vec2f, 3>(vec2f(-1, -1), vec2f(3, -1), vec2f(-1, 3));
  return vec4f(vertices[index], 0, 1);
}

fn inverseDirection(direction: vec3f) -> vec3f {
  let nonzero = select(vec3f(-1e-8), vec3f(1e-8), direction >= vec3f(0));
  return 1.0 / select(direction, nonzero, abs(direction) < vec3f(1e-8));
}

fn rayInterval(origin: vec3f, inverse: vec3f, low: vec3f, high: vec3f, range: f32) -> vec2f {
  let a = (low - origin) * inverse;
  let b = (high - origin) * inverse;
  let near = min(a, b);
  let far = max(a, b);
  return vec2f(max(0.0, max(near.x, max(near.y, near.z))), min(range, min(far.x, min(far.y, far.z))));
}

fn rayHitsBox(origin: vec3f, inverse: vec3f, low: vec3f, high: vec3f, range: f32) -> bool {
  let interval = rayInterval(origin, inverse, low, high, range);
  return interval.x <= interval.y;
}

fn address(cell: vec3u, size: vec3u) -> u32 {
  return cell.x + size.x * (cell.y + size.y * cell.z);
}

// The walker uses cell units. Terrain can skip empty 64³ and 16³ groups.
// A fragment has its own compact bitfield and walks only within its local grid.
fn occupied(origin: vec3f, direction: vec3f, range: f32, size: vec3u, terrainGrid: bool, words: u32) -> bool {
  let inverse = inverseDirection(direction);
  let side = select(vec3f(0), vec3f(1), direction >= vec3f(0));
  let interval = rayInterval(origin, inverse, vec3f(0), vec3f(size), range);
  var travelled = interval.x;
  const stepBias = 0.0005;
  for (var step = 0u; step < size.x + size.y + size.z + 3u && travelled < interval.y; step++) {
    let point = origin + direction * (travelled + stepBias);
    let cell = vec3u(clamp(floor(point), vec3f(0), vec3f(size) - 1.0));
    var level = 1u;
    if (terrainGrid) {
      level = 64u;
      let coarse = address(cell >> vec3u(6), size >> vec3u(6));
      if (terrain[coarse] != 0u) {
        level = 16u;
        let brick = address(cell >> vec3u(4), size >> vec3u(4));
        if (terrain[${coarseCount}u + brick] != 0u) {
          level = 1u;
          let bit = address(cell & vec3u(15), vec3u(16));
          let block = ${coarseCount + brickCount}u + brick * 128u;
          if ((terrain[block + (bit >> 5u)] & (1u << (bit & 31u))) != 0u) { return true; }
        }
      }
    } else {
      let bit = address(cell, size);
      if ((bodyVoxels[words + (bit >> 5u)] & (1u << (bit & 31u))) != 0u) { return true; }
    }
    let boundary = (vec3f(cell / level) + side) * f32(level);
    let crossing = (boundary - origin) * inverse;
    travelled = max(travelled + stepBias, min(crossing.x, min(crossing.y, crossing.z)));
  }
  return false;
}

fn occluded(point: vec3f, direction: vec3f, range: f32) -> bool {
  if (traceTerrain && occupied(point / pitch, direction, range / pitch, terrainSize, true, 0u)) { return true; }
  let inverse = inverseDirection(direction);
  if (!traceBodies || frame.control.z == 0.0) { return false; }
  let end = bodyBounds[0].escape;
  for (var index = 0u; index < end;) {
    let node = bodyBounds[index];
    if (!rayHitsBox(point, inverse, node.low, node.high, range)) {
      index = node.escape;
      continue;
    }
    if (node.item != innerNode) {
      let body = bodies[node.item];
      let inverseRotation = vec4f(-body.rotation.xyz, body.rotation.w);
      let origin = rotate(point - body.origin.xyz, inverseRotation) - body.gridMin.xyz;
      let localDirection = rotate(direction, inverseRotation);
      if (occupied(origin / pitch, localDirection, range / pitch, body.grid.xyz, false, body.grid.w)) { return true; }
    }
    index++;
  }
  return false;
}

fn lighting(point: vec3f, normal: vec3f) -> vec2f {
  let start = point + normal * rayBias;
  var visible = 1.0;
  if (dot(normal, frame.sun.xyz) > 0.0 && occluded(start, frame.sun.xyz, shadowRange)) {
    visible = 0.0;
  }
  let across = normalize(cross(select(vec3f(0, 1, 0), vec3f(1, 0, 0), abs(normal.y) > 0.9), normal));
  let along = cross(normal, across);
  let hemisphere = array<vec3f, 4>(
    normalize(normal * 0.75 + across * 0.66), normalize(normal * 0.75 - across * 0.66),
    normalize(normal * 0.6 + along * 0.8), normalize(normal * 0.6 - along * 0.8));
  var ambient = 1.0;
  for (var i = 0u; i < 4u; i++) {
    if (occluded(start, hemisphere[i], aoRadius)) { ambient -= 0.25; }
  }
  return vec2f(visible, ambient);
}

fn affected(point: vec3f, sunInverse: vec3f, bounds: BoundsNode) -> bool {
  let padding = vec3f(rayBias + 0.0001);
  let low = bounds.low - padding;
  let high = bounds.high + padding;
  let distance = max(max(low - point, point - high), vec3f(0));
  return dot(distance, distance) <= aoRadius * aoRadius ||
    rayHitsBox(point, sunInverse, low, high, shadowRange);
}

fn invalidatedAt(point: vec4f, sunInverse: vec3f) -> bool {
  if (point.w == 0.0) { return false; }
  let end = invalidated[0].escape;
  for (var index = 0u; index < end;) {
    let node = invalidated[index];
    if (!affected(point.xyz, sunInverse, node)) {
      index = node.escape;
      continue;
    }
    if (node.item != innerNode) { return true; }
    index++;
  }
  return false;
}

`;

export const lagoonBaseShader = sharedShader + /* wgsl */ `
@group(0) @binding(3) var history: texture_2d<f32>;

fn phaseOffset(phase: u32) -> vec2i {
  let quadrant=vec2i(i32(phase & 1u), i32(phase >> 1u));
  return quadrant*(lightStride/2)+vec2i(lightStride/4);
}

fn samplePixel(pixel: vec2i, phase: u32) -> vec2i {
  return min(pixel * lightStride + phaseOffset(phase), vec2i(frame.screen.xy) - 1);
}

fn compatible(point: vec4f, candidate: vec4f, normal: vec3f, candidateNormal: vec3f) -> bool {
  if (candidate.w == 0.0 || dot(normal, candidateNormal) < 0.99) { return false; }
  let delta = point.xyz - candidate.xyz;
  return abs(dot(delta, normal)) < 0.045 && abs(dot(delta, frame.forward.xyz)) < 0.28;
}

@fragment fn halfLight(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
  let halfPixel = vec2i(pixel.xy);
  let phase = u32(frame.control.x);
  let sample = samplePixel(halfPixel, phase);
  let point = textureLoad(positions, sample, 0);
  if (point.w == 0.0) { return vec4f(0); }
  if (point.w > 1.5) { return vec4f(1, 1, 0, 1); }
  let normal = textureLoad(normals, sample, 0).xyz;
  if (frame.control.y != 0.0) {
    let oldSample = samplePixel(halfPixel, (phase + 3u) % 4u);
    let previous = textureLoad(history, halfPixel, 0);
    let oldPoint = textureLoad(oldPositions, oldSample, 0);
    let oldNormal = textureLoad(oldNormals, oldSample, 0).xyz;
    if (previous.w == 0.0 || !compatible(point, oldPoint, normal, oldNormal)) {
      return vec4f(lighting(point.xyz, normal), 0, 1);
    }
    // History contains all four phases, including surfaces that were just removed.
    if (rejectDirtyHistory && frame.control.w != 0.0) {
      let sunInverse = inverseDirection(frame.sun.xyz);
      let sampleCount = select(4u, 1u, lightStride == 1);
      for (var earlier = 0u; earlier < sampleCount; earlier++) {
        let previousPixel = samplePixel(halfPixel, earlier);
        let before = textureLoad(oldPositions, previousPixel, 0);
        let after = textureLoad(positions, previousPixel, 0);
        if (invalidatedAt(before, sunInverse) || (any(before != after) && invalidatedAt(after, sunInverse))) {
          return vec4f(lighting(point.xyz, normal), 0, 1);
        }
      }
    }
    // Four identical samples cover the entire rotating 2x2 pattern. Dirty receivers
    // and changed views take the fresh-light path above before they can reuse it.
    if (reuseStableLight && previous.z >= 4.) { return previous; }
    let light = lighting(point.xyz, normal);
    let streak = select(0., previous.z + 1., reuseStableLight && all(previous.xy == light));
    return vec4f(mix(previous.xy, light, .25), streak, 1);
  }
  return vec4f(lighting(point.xyz, normal), 0, 1);
}

fn upsample(pixel: vec2i, point: vec4f, normal: vec3f) -> vec2f {
  if (lightStride == 1) { return textureLoad(history, pixel, 0).xy; }
  let phase = u32(frame.control.x);
  let samplePosition = vec2f(pixel - phaseOffset(phase)) / f32(lightStride);
  let base = vec2i(floor(samplePosition));
  let fraction = fract(samplePosition);
  let last = vec2i(textureDimensions(history)) - 1;
  var weightSum = 0.0;
  var result = vec2f(0);
  for (var y = 0; y <= 1; y++) {
    for (var x = 0; x <= 1; x++) {
      let offset = vec2i(x, y);
      let halfPixel = clamp(base + offset, vec2i(0), last);
      let sample = samplePixel(halfPixel, phase);
      let candidate = textureLoad(positions, sample, 0);
      if (!compatible(point, candidate, normal, textureLoad(normals, sample, 0).xyz)) { continue; }
      let bilinear = 1.0 - abs(fraction - vec2f(offset));
      let depth = abs(dot(point.xyz - candidate.xyz, frame.forward.xyz));
      let weight = max(0.001, bilinear.x * bilinear.y) / (1.0 + 10.0 * depth);
      result += textureLoad(history, halfPixel, 0).xy * weight;
      weightSum += weight;
    }
  }
  if (weightSum == 0.0) { return vec2f(1); }
  return result / weightSum;
}
`;

// Rotating subpixel samples with independent history per screen pixel.
export const sprengplatzShader = sharedShader + /* wgsl */ `
@group(0) @binding(3) var history: texture_2d<u32>;

fn phaseOffset(phase: u32) -> vec2i { return vec2i(i32(phase & 1u), i32(phase >> 1u)); }

// One word per 2×2 tile. Each five-bit slot holds exact AO (0–4), sun (0–1) and validity.
const lightSlotMask = 31u;
const lightValidBit = 16u;
const lightHistoryMask = 0xfffffu;

fn lightSlot(word: u32, phase: u32) -> u32 { return (word >> (5u * phase)) & lightSlotMask; }
fn lightFactors(slot: u32) -> vec2f { return vec2f(f32((slot >> 3u) & 1u), f32(slot & 7u) * 0.25); }

fn sameSurface(point: vec4f, pixel: vec2i, oldPoint: vec4f) -> bool {
  if (point.w == 0.0 || oldPoint.w == 0.0) { return false; }
  let delta = point.xyz - oldPoint.xyz;
  let normal = textureLoad(normals, pixel, 0);
  let oldNormal = textureLoad(oldNormals, pixel, 0);
  return dot(delta, delta) <= 0.0005 * 0.0005 && normal.w == oldNormal.w &&
    dot(normal.xyz - oldNormal.xyz, normal.xyz - oldNormal.xyz) <= 0.000001;
}

@fragment fn halfLight(@builtin(position) pixel: vec4f) -> @location(0) u32 {
  let halfPixel = vec2i(pixel.xy);
  let phase = u32(frame.control.x);
  let origin = halfPixel * 2;
  var word = 0u;
  if (frame.control.y != 0.0) {
    word = textureLoad(history, halfPixel, 0).x & lightHistoryMask;
    if (frame.control.y == 2.0 && word != 0u) {
      let sunInverse = inverseDirection(frame.sun.xyz);
      for (var slot = 0u; slot < 4u; slot++) {
        if (slot == phase || (lightSlot(word, slot) & lightValidBit) == 0u) { continue; }
        let at = origin + phaseOffset(slot);
        let before = textureLoad(oldPositions, at, 0);
        let after = textureLoad(positions, at, 0);
        if (!sameSurface(after, at, before) ||
          (rejectDirtyHistory && frame.control.w != 0.0 &&
            (invalidatedAt(after, sunInverse) || (any(before != after) && invalidatedAt(before, sunInverse))))) {
          word &= ~(lightSlotMask << (5u * slot));
        }
      }
    }
  }
  let sample = origin + phaseOffset(phase);
  let shift = 5u * phase;
  word &= ~(lightSlotMask << shift);
  if (all(sample < vec2i(frame.screen.xy))) {
    let point = textureLoad(positions, sample, 0);
    if (point.w != 0.0) {
      let light = lighting(point.xyz, textureLoad(normals, sample, 0).xyz);
      word |= (lightValidBit | (u32(light.x) << 3u) | u32(light.y * 4.0)) << shift;
    }
  }
  return word;
}

fn reconstructLight(pixel: vec2i, point: vec4f, surface: vec4f) -> vec2f {
  let halfPixel = pixel / 2;
  let word = textureLoad(history, halfPixel, 0).x;
  let phase = u32(pixel.x & 1) | (u32(pixel.y & 1) << 1u);
  let own = lightSlot(word, phase);
  if ((own & lightValidBit) != 0u) { return lightFactors(own); }

  // Missing samples borrow light only from the same receiver plane on the fixed screen grid.
  var weightSum = 0.0;
  var result = vec2f(0);
  for (var slot = 0u; slot < 4u; slot++) {
    let sample = lightSlot(word, slot);
    if ((sample & lightValidBit) == 0u) { continue; }
    let at = halfPixel * 2 + phaseOffset(slot);
    let candidate = textureLoad(positions, at, 0);
    let otherSurface = textureLoad(normals, at, 0);
    if (otherSurface.w != surface.w || dot(surface.xyz, otherSurface.xyz) < 0.99 ||
      abs(dot(candidate.xyz - point.xyz, surface.xyz)) > 0.005) { continue; }
    let offset = vec2f(pixel - at);
    let weight = 1.0 / (1.0 + dot(offset, offset));
    result += lightFactors(sample) * weight;
    weightSum += weight;
  }
  if (weightSum == 0.0) { return lighting(point.xyz, surface.xyz); }
  return result / weightSum;
}

@fragment fn compose(@builtin(position) position: vec4f) -> @location(0) vec4f {
  let pixel = vec2i(position.xy);
  let point = textureLoad(positions, pixel, 0);
  let sky = mix(vec3f(0.66, 0.73, 0.77), vec3f(0.24, 0.40, 0.54),
    clamp(1.0 - position.y / frame.screen.y, 0, 1));
  if (point.w == 0.0) { return vec4f(sky, 1); }
  let surface = textureLoad(normals, pixel, 0);
  let normal = surface.xyz;
  let factors = reconstructLight(pixel, point, surface);
  let cell = floor((point.xyz - normal * 0.001) / pitch);
  let variation = 0.91 + 0.12 * fract(sin(dot(cell, vec3f(12.9898, 65.39, 78.233))) * 43758.5453);
  let slate = mix(vec3f(0.39, 0.38, 0.33), vec3f(0.63, 0.57, 0.45), clamp(point.y * 0.6, 0, 1));
  let color = mix(slate, vec3f(0.67, 0.46, 0.29), surface.w) * variation;
  let intensity = 0.31 + 0.31 * factors.y + 0.65 * max(0.0, dot(normal, frame.sun.xyz)) * factors.x;
  let mist = 1.0 - exp(-length(point.xyz - frame.eye.xyz) * 0.006);
  return vec4f(mix(color * intensity, sky, mist), 1);
}
`;
