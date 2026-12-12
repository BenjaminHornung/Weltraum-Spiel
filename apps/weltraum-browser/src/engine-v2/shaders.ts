import { blockSize, cellMeters } from "./protocol";
import { brickCount, coarseCount, terrainBricks } from "./voxelLighting";
import { srgbColorWGSL } from "./colorSpace";

const surfaceProjection = /* wgsl */ `
struct Frame {
  eye: vec4f,
  right: vec4f,
  up: vec4f,
  forward: vec4f,
  screen: vec4f, // width, height, tangent, aspect
  sun: vec4f,
  control: vec4f, // phase, history mode (reset, reuse, check surfaces), body count, invalidation count
}
const clipNear = 0.08;
fn clipScale(lagoon: bool) -> f32 { return select(1.0005, 1.0000714, lagoon); }
fn surfaceLayer(owner: f32) -> f32 { return select(select(1.0, 2.0, owner >= 2.0), 3.0, owner >= 8.0); }
`;

export const surfacePositionResolveShader = surfaceProjection + /* wgsl */ `
override lagoonMode: bool = false;
@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var rawPositions: texture_2d<f32>;
@group(0) @binding(2) var normals: texture_2d<f32>;
@group(0) @binding(3) var depths: texture_depth_2d;
@group(0) @binding(4) var oldPositions: texture_2d<f32>;
@group(0) @binding(5) var oldNormals: texture_2d<f32>;
@group(0) @binding(6) var oldDepths: texture_depth_2d;
@group(0) @binding(7) var positions: texture_storage_2d<rgba32float, write>;
@group(0) @binding(8) var planes: texture_2d<f32>;

fn agreesWithDepth(point: vec3f, depth: f32) -> bool {
  let forward = frame.forward.xyz;
  let z = dot(point - frame.eye.xyz, forward);
  if (z <= 0.0) { return false; }
  let zMargin = dot(abs(point) + abs(frame.eye.xyz), abs(forward)) * 0.000001;
  let tolerance = 32.0 / 16777215.0 + clipNear * zMargin / (z * z);
  return abs(clipScale(lagoonMode) - clipNear / z - depth) <= tolerance;
}

fn recoverPosition(ray: vec3f, depth: f32, surface: vec4f, rasterPlane: f32) -> vec3f {
  let scale = clipScale(lagoonMode);
  let viewDepth = clipNear / (scale - depth);
  var point = frame.eye.xyz + ray * viewDepth;
  let n = surface.xyz;
  let axis = select(select(2u, 1u, abs(n.y) == 1.0), 0u, abs(n.x) == 1.0);
  var basis = vec3f(0);
  basis[axis] = 1.0;
  let axisAligned = all(abs(n) == basis);

  // Bound the raster footprint by half a pixel per axis and allow for clip/divide
  // rounding and depth24plus quantization before accepting the measured plane.
  let spread = frame.screen.z * (abs(dot(frame.right.xyz, n)) + abs(dot(frame.up.xyz, n))) / frame.screen.y;
  let slope = dot(ray, n);
  if (abs(slope) <= max(spread, 0.000001)) { return point; }
  let depthMargin = 8.0 / 16777215.0;
  let nearZ = clipNear / (scale - max(0.0, depth - depthMargin));
  let farZ = clipNear / (scale - min(1.0, depth + depthMargin));
  let a = (slope - spread) * vec2f(nearZ, farZ);
  let b = (slope + spread) * vec2f(nearZ, farZ);
  let origin = dot(frame.eye.xyz, n);
  let lo = origin + min(a.x, a.y);
  let hi = origin + max(b.x, b.y);
  var plane = rasterPlane;
  if (!(plane >= lo && plane <= hi)) {
    // A missing plane can still be deduced for an unambiguous static core face.
    if (surface.w != 0.0 || !axisAligned) { return point; }
    let pitch = ${cellMeters};
    let planeIndex = ceil(lo / pitch);
    if (planeIndex != floor(hi / pitch)) { return point; }
    plane = planeIndex * pitch;
  }
  let t = (plane - origin) / slope;
  if (t < clipNear / scale || t >= clipNear / (scale - 1.0)) { return point; }
  point = frame.eye.xyz + ray * t;
  if (axisAligned) { point[axis] = plane * n[axis]; }
  return point;
}

@compute @workgroup_size(8, 8)
fn resolvePositions(@builtin(global_invocation_id) id: vec3u) {
  if (any(id.xy >= vec2u(frame.screen.xy))) { return; }
  let pixel = vec2i(id.xy);
  var point = textureLoad(rawPositions, pixel, 0);
  let normal = textureLoad(normals, pixel, 0);
  let hasNormal = any(normal.xyz != vec3f(0));
  let layer = surfaceLayer(normal.w);
  let depth = textureLoad(depths, pixel, 0);
  let repair = point.w == 0.0 || depth >= 1.0 ||
    (hasNormal && (point.w != layer || !agreesWithDepth(point.xyz, depth)));
  if (repair) {
    point = vec4f(0);
    if (depth < 1.0 && hasNormal) {
      // Only a stationary, unchanged scene can reuse its original interpolated position.
      if (frame.control.y == 1.0 && depth == textureLoad(oldDepths, pixel, 0) &&
          all(normal == textureLoad(oldNormals, pixel, 0))) {
        let previous = textureLoad(oldPositions, pixel, 0);
        if (previous.w == layer) { point = previous; }
      }
      if (point.w == 0.0) {
        let ndc = (vec2f(pixel) + 0.5) / frame.screen.xy * vec2f(2, -2) + vec2f(-1, 1);
        let ray = frame.forward.xyz + frame.right.xyz * (ndc.x * frame.screen.z * frame.screen.w)
          + frame.up.xyz * (ndc.y * frame.screen.z);
        point = vec4f(recoverPosition(ray, depth, normal, textureLoad(planes, pixel, 0).x), layer);
      }
    }
  }
  textureStore(positions, pixel, point);
}
`;

export function createMeshShader(paletteShader = "",air = "") {
  const defaultAlbedo = `mix(slate, ${srgbColorWGSL(0.67, 0.46, 0.29)}, surface.w)`;
  const albedo = paletteShader ? `sceneColor(surface.w, ${defaultAlbedo})` : defaultAlbedo;
  return surfaceProjection + paletteShader + /* wgsl */ `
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
override reuseStableLight: bool = true;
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
  let side = ${paletteShader ? "u32(origin.w) & 7u" : "u32(origin.w)"};
  let axis = side / 2u;
  let positive = side % 2u == 1u;
  let uv = corners[select(5u - index, index, positive)] * size;
  var point = origin.xyz;
  point[(axis + 1u) % 3u] += uv.x;
  point[(axis + 2u) % 3u] += uv.y;
  var normal = vec3f(0);
  normal[axis] = select(-1.0, 1.0, positive);
  ${paletteShader ? `// Faces of a city world carry their palette ID above the side bits; other faces use the object tag.
  let faceMaterial = u32(origin.w) >> 3u;
  let owner = select(object.origin.w, -f32(faceMaterial), faceMaterial != 0u);` : "let owner = object.origin.w + fract(origin.w);"}
  return Vertex(vec4f(0), rotate(point, object.rotation) + object.origin.xyz,
    rotate(normal, object.rotation), owner);
}

@vertex fn meshVertex(@builtin(vertex_index) index: u32, @location(0) origin: vec4f, @location(1) size: vec2f) -> Vertex {
  var vertex = faceVertex(index, origin, size);
  let relative = vertex.point - frame.eye.xyz;
  let z = dot(relative, frame.forward.xyz);
  vertex.clip = vec4f(dot(relative, frame.right.xyz) / (frame.screen.z * frame.screen.w),
    dot(relative, frame.up.xyz) / frame.screen.z, z * clipScale(lagoonMode) - clipNear, z);
  return vertex;
}

struct Surface {
  @location(0) position: vec4f,
  @location(1) normal: vec4f,
  @location(2) plane: f32,
}

@fragment fn meshFragment(vertex: Vertex) -> Surface {
  // Record the plane with the same normal precision as the rgba16float attachment.
  let n = quantizeToF16(vertex.normal);
  return Surface(vec4f(vertex.point, surfaceLayer(vertex.body)), vec4f(n, vertex.body), dot(n, vertex.point));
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
    var extent = vec3u(1);
    if (terrainGrid) {
      extent = vec3u(64);
      let coarse = address(cell >> vec3u(6), size >> vec3u(6));
      if (terrain[coarse] != 0u) {
        extent = vec3u(16);
        let brick = address(cell >> vec3u(4), size >> vec3u(4));
        let mask = terrain[${coarseCount}u + brick];
        if (mask != 0u) {
          let local = cell & vec3u(15);
          let part = address(local >> vec3u(3,1,3), vec3u(2,8,2));
          extent = vec3u(8,2,8);
          if ((mask & (1u << part)) != 0u) {
            extent = vec3u(1);
            let bit = address(local, vec3u(16));
            let block = ${coarseCount + brickCount}u + brick * 128u;
            if ((terrain[block + (bit >> 5u)] & (1u << (bit & 31u))) != 0u) { return true; }
          }
        }
      }
    } else {
      let bit = address(cell, size);
      if ((bodyVoxels[words + (bit >> 5u)] & (1u << (bit & 31u))) != 0u) { return true; }
    }
    let boundary = vec3f(cell & ~(extent - vec3u(1))) + side * vec3f(extent);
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

@group(0) @binding(3) var history: texture_2d<u32>;

fn phaseOffset(phase: u32) -> vec2i {
  let quadrant = vec2i(i32(phase & 1u), i32(phase >> 1u));
  return quadrant * (lightStride / 2) + vec2i(lightStride / 4);
}

// One word per light tile. Each five-bit slot holds exact AO (0–4), sun (0–1) and validity.
const lightSlotMask = 31u;
const lightValidBit = 16u;

fn lightSlot(word: u32, phase: u32) -> u32 { return (word >> (5u * phase)) & lightSlotMask; }
fn lightFactors(slot: u32) -> vec2f { return vec2f(f32((slot >> 3u) & 1u), f32(slot & 7u) * 0.25); }

fn sameSurface(point: vec4f, pixel: vec2i, oldPoint: vec4f) -> bool {
  if (point.w != 1.0 || point.w != oldPoint.w) { return false; }
  let delta = point.xyz - oldPoint.xyz;
  let normal = textureLoad(normals, pixel, 0);
  let oldNormal = textureLoad(oldNormals, pixel, 0);
  return dot(delta, delta) <= 0.0005 * 0.0005 && normal.w == oldNormal.w &&
    dot(normal.xyz - oldNormal.xyz, normal.xyz - oldNormal.xyz) <= 0.000001;
}

@fragment fn halfLight(@builtin(position) pixel: vec4f) -> @location(0) u32 {
  let halfPixel = vec2i(pixel.xy);
  let origin = halfPixel * lightStride;
  var previous = 0u;
  if (frame.control.y != 0.0) {
    previous = textureLoad(history, halfPixel, 0).x;
    if (reuseStableLight && frame.control.y == 1.0) { return previous; }
  }
  let sunInverse = inverseDirection(frame.sun.xyz);
  let slotCount = select(4u, 1u, lightStride == 1);
  var word = 0u;
  for (var slot = 0u; slot < slotCount; slot++) {
    let sample = origin + phaseOffset(slot);
    if (any(sample >= vec2i(frame.screen.xy))) { continue; }
    let point = textureLoad(positions, sample, 0);
    if (point.w != 1.0) { continue; }
    let shift = 5u * slot;
    let old = lightSlot(previous, slot);
    if (frame.control.y == 2.0 && (old & lightValidBit) != 0u) {
      let before = textureLoad(oldPositions, sample, 0);
      if (sameSurface(point, sample, before) &&
        !(rejectDirtyHistory && frame.control.w != 0.0 &&
          (invalidatedAt(point, sunInverse) || (any(before != point) && invalidatedAt(before, sunInverse))))) {
        word |= old << shift;
        continue;
      }
    }
    let light = lighting(point.xyz, textureLoad(normals, sample, 0).xyz);
    word |= (lightValidBit | (u32(light.x) << 3u) | u32(light.y * 4.0)) << shift;
  }
  return word;
}

fn reconstructLight(pixel: vec2i, point: vec4f, surface: vec4f) -> vec2f {
  let halfPixel = pixel / lightStride;
  let word = textureLoad(history, halfPixel, 0).x;
  let local = pixel - halfPixel * lightStride;
  let quadrant = local / max(lightStride / 2, 1);
  let phase = u32(quadrant.x + 2 * quadrant.y);
  let own = lightSlot(word, phase);
  if (all(local == phaseOffset(phase)) && (own & lightValidBit) != 0u) { return lightFactors(own); }

  // Missing samples borrow light only from the same receiver plane on the fixed screen grid.
  var weightSum = 0.0;
  var result = vec2f(0);
  for (var slot = 0u; slot < 4u; slot++) {
    let sample = lightSlot(word, slot);
    if ((sample & lightValidBit) == 0u) { continue; }
    let at = halfPixel * lightStride + phaseOffset(slot);
    let candidate = textureLoad(positions, at, 0);
    let otherSurface = textureLoad(normals, at, 0);
    if (candidate.w != point.w || otherSurface.w != surface.w || dot(surface.xyz, otherSurface.xyz) < 0.99 ||
      abs(dot(candidate.xyz - point.xyz, surface.xyz)) > 0.005) { continue; }
    let offset = vec2f(pixel - at);
    let weight = 1.0 / (1.0 + dot(offset, offset));
    result += lightFactors(sample) * weight;
    weightSum += weight;
  }
  if (weightSum == 0.0) { return lighting(point.xyz, surface.xyz); }
  return result / weightSum;
}

${air}
@fragment fn compose(@builtin(position) position: vec4f) -> @location(0) vec4f {
  let pixel = vec2i(position.xy);
  let point = textureLoad(positions, pixel, 0);
  let sky = mix(${srgbColorWGSL(0.66, 0.73, 0.77)}, ${srgbColorWGSL(0.24, 0.40, 0.54)},
    clamp(1.0 - position.y / frame.screen.y, 0, 1));
  ${air?`let ndc=vec2f(2.,-2.)*position.xy/frame.screen.xy+vec2f(-1,1);
  let ray=normalize(frame.forward.xyz+ndc.x*frame.screen.z*frame.screen.w*frame.right.xyz+ndc.y*frame.screen.z*frame.up.xyz);`:""}
  if (point.w == 0.0) { return vec4f(${air?"airPath(sky,ray,1024.)":"sky"}, 1); }
  let surface = textureLoad(normals, pixel, 0);
  let normal = surface.xyz;
  let factors = reconstructLight(pixel, point, surface);
  let cell = floor((point.xyz - normal * 0.001) / pitch);
  let variation = 0.91 + 0.12 * fract(sin(dot(cell, vec3f(12.9898, 65.39, 78.233))) * 43758.5453);
  let slate = mix(${srgbColorWGSL(0.39, 0.38, 0.33)}, ${srgbColorWGSL(0.63, 0.57, 0.45)}, clamp(point.y * 0.6, 0, 1));
  let color = ${albedo} * variation;
  let intensity = 0.31 + 0.31 * factors.y + 0.65 * max(0.0, dot(normal, frame.sun.xyz)) * factors.x;
  let mist = 1.0 - exp(-length(point.xyz - frame.eye.xyz) * 0.006);
  let lit=mix(color * intensity, sky, mist);
  return vec4f(${air?"airPath(lit,ray,length(point.xyz-frame.eye.xyz))":"lit"}, 1);
}
`;
}

export const sprengplatzShader = createMeshShader();
