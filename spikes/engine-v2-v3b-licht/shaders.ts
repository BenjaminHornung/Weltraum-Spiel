import { aoRadius, bodyAxes, bodyPosition, cellSize, rayBias, shadowRange } from "./scene.js";

const vector = (components: number[]) => `vec3f(${components.map(value => value.toFixed(9)).join(", ")})`;

export function lightingShader(scene: ReturnType<typeof import("./scene.js").createScene>) {
  return /* wgsl */ `
struct Frame {
  eye: vec4f,
  right: vec4f,
  up: vec4f,
  forward: vec4f,
  sun: vec4f,
  screen: vec4f,
  control: vec4u, // mode, subpixel phase, has history, dirty face count
  changes: vec4u, // use the invalidation mask for the current half-resolution pass
}
struct Face {
  center: vec4f, // world position and local normal axis (plus six for the tilted body)
  normal: vec4f, // world normal and material
}
@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<storage, read> voxels: array<u32>;
@group(0) @binding(2) var<storage, read> faces: array<Face>;
@group(0) @binding(3) var positions: texture_2d<f32>;
@group(0) @binding(4) var history: texture_2d<f32>;
@group(0) @binding(5) var<storage, read> dirtyFaces: array<u32>;
@group(0) @binding(6) var<storage, read_write> writeCache: array<vec2f>;
@group(0) @binding(7) var<storage, read> cache: array<vec2f>;
@group(0) @binding(8) var<storage, read> invalidated: array<u32>;

const pitch = ${cellSize};
const bodyX = ${vector(bodyAxes[0])};
const bodyY = ${vector(bodyAxes[1])};
const bodyZ = ${vector(bodyAxes[2])};
const bodyOrigin = ${vector(bodyPosition)};
const directions = array<vec3f, 6>(
  vec3f(1, 0, 0), vec3f(-1, 0, 0), vec3f(0, 1, 0), vec3f(0, -1, 0), vec3f(0, 0, 1), vec3f(0, 0, -1));

fn toBody(v: vec3f) -> vec3f { return vec3f(dot(v, bodyX), dot(v, bodyY), dot(v, bodyZ)); }
fn fromBody(v: vec3f) -> vec3f { return bodyX * v.x + bodyY * v.y + bodyZ * v.z; }

fn address(cell: vec3u, size: vec3u) -> u32 {
  return cell.x + size.x * (cell.y + size.y * cell.z);
}

// Ray distance is in cell units here. The same walker serves both local grids.
fn occupied(origin: vec3f, direction: vec3f, range: f32, size: vec3u, coarseBase: u32, brickBase: u32) -> bool {
  let safe = select(direction, select(vec3f(-1e-8), vec3f(1e-8), direction >= vec3f(0)), abs(direction) < vec3f(1e-8));
  let inverse = 1.0 / safe;
  let side = select(vec3f(0), vec3f(1), direction >= vec3f(0));
  let low = -origin * inverse;
  let high = (vec3f(size) - origin) * inverse;
  let near = min(low, high);
  let far = max(low, high);
  let stop = min(range, min(far.x, min(far.y, far.z)));
  var travelled = max(0.0, max(near.x, max(near.y, near.z)));
  // At a crossing, sample inside the new cell instead of re-entering the previous one.
  const stepBias = 0.0005;
  for (var step = 0u; step < size.x + size.y + size.z + 3u && travelled < stop; step++) {
    let point = origin + direction * (travelled + stepBias);
    let cell = vec3u(clamp(floor(point), vec3f(0), vec3f(size) - 1.0));
    var level = 64u;
    if (voxels[coarseBase + address(cell >> vec3u(6), size >> vec3u(6))] != 0u) {
      level = 16u;
      let block = voxels[brickBase + address(cell >> vec3u(4), size >> vec3u(4))];
      if (block != 0u) {
        level = 1u;
        let local = address(cell & vec3u(15), vec3u(16));
        if ((voxels[block + (local >> 5u)] & (1u << (local & 31u))) != 0u) { return true; }
      }
    }
    let boundary = (vec3f(cell / level) + side) * f32(level);
    let crossing = (boundary - origin) * inverse;
    travelled = max(travelled + stepBias, min(crossing.x, min(crossing.y, crossing.z)));
  }
  return false;
}

fn occluded(point: vec3f, direction: vec3f, range: f32) -> bool {
  if (occupied((point - ${vector(scene.worldLayout.origin)}) / pitch, direction, range / pitch,
      vec3u(${scene.worldLayout.dimensions.join(", ")}), ${scene.worldLayout.base}u, ${scene.worldLayout.directory}u)) {
    return true;
  }
  return occupied((toBody(point - bodyOrigin) - ${vector(scene.bodyLayout.origin)}) / pitch, toBody(direction),
    range / pitch, vec3u(${scene.bodyLayout.dimensions.join(", ")}), ${scene.bodyLayout.base}u, ${scene.bodyLayout.directory}u);
}

fn tangent(normal: vec3f) -> vec3f {
  return normalize(cross(select(vec3f(0, 1, 0), vec3f(1, 0, 0), abs(normal.y) > 0.9), normal));
}

fn lighting(position: vec3f, normal: vec3f) -> vec2f {
  let start = position + normal * ${rayBias};
  var visible = 1.0;
  if (dot(normal, frame.sun.xyz) > 0.0 && occluded(start, frame.sun.xyz, ${shadowRange}.0)) { visible = 0.0; }
  let across = tangent(normal);
  let along = cross(normal, across);
  let hemisphere = array<vec3f, 4>(
    normalize(normal * 0.75 + across * 0.66), normalize(normal * 0.75 - across * 0.66),
    normalize(normal * 0.6 + along * 0.8), normalize(normal * 0.6 - along * 0.8));
  var ambient = 1.0;
  for (var i = 0u; i < 4u; i++) {
    if (occluded(start, hemisphere[i], ${aoRadius})) { ambient -= 0.25; }
  }
  return vec2f(visible, ambient);
}

struct Vertex {
  @builtin(position) position: vec4f,
  @location(0) world: vec3f,
  @location(1) @interpolate(flat) face: u32,
}

@vertex fn meshVertex(@builtin(vertex_index) index: u32, @location(0) id: u32) -> Vertex {
  let corners = array<vec2f, 6>(
    vec2f(-1, -1), vec2f(1, -1), vec2f(-1, 1), vec2f(-1, 1), vec2f(1, -1), vec2f(1, 1));
  let face = faces[id];
  let axis = u32(face.center.w);
  let normal = directions[axis % 6u];
  let across = tangent(normal);
  let offset = (across * corners[index].x + cross(normal, across) * corners[index].y) * pitch * 0.5;
  let world = face.center.xyz + select(offset, fromBody(offset), axis >= 6u);
  let relative = world - frame.eye.xyz;
  let z = dot(relative, frame.forward.xyz);
  return Vertex(vec4f(dot(relative, frame.right.xyz) / (frame.screen.z * frame.screen.w),
    dot(relative, frame.up.xyz) / frame.screen.z, z - 0.08, z), world, id);
}

@fragment fn meshFragment(input: Vertex) -> @location(0) vec4f {
  return vec4f(input.world, f32(input.face + 1u));
}

@vertex fn fullScreen(@builtin(vertex_index) index: u32) -> @builtin(position) vec4f {
  let vertices = array<vec2f, 3>(vec2f(-1, -1), vec2f(3, -1), vec2f(-1, 3));
  return vec4f(vertices[index], 0, 1);
}

fn normalAt(point: vec4f) -> vec3f { return faces[u32(point.w) - 1u].normal.xyz; }

fn phaseOffset(phase: u32) -> vec2i { return vec2i(i32(phase & 1u), i32(phase >> 1u)); }
fn compatible(point: vec4f, candidate: vec4f, normal: vec3f) -> bool {
  if (candidate.w == 0.0 || dot(normalAt(candidate), normal) < 0.99) { return false; }
  let delta = point.xyz - candidate.xyz;
  return abs(dot(delta, normal)) < 0.045 && abs(dot(delta, frame.forward.xyz)) < 0.28;
}

@fragment fn halfLight(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
  let halfPixel = vec2i(pixel.xy);
  let phase = frame.control.y;
  let point = textureLoad(positions, halfPixel * 2 + phaseOffset(phase), 0);
  if (point.w == 0.0) { return vec4f(0); }
  let normal = normalAt(point);
  let current = lighting(point.xyz, normal);
  if (frame.control.z != 0u) {
    let oldPhase = (phase + 3u) % 4u;
    let oldPoint = textureLoad(positions, halfPixel * 2 + phaseOffset(oldPhase), 0);
    let previous = textureLoad(history, halfPixel, 0);
    let sameSurface = previous.z == oldPoint.w;
    var stale = false;
    if (frame.changes.x != 0u) {
      // The accumulated value may include any of this texel's four earlier phases.
      for (var samplePhase = 0u; samplePhase < 4u; samplePhase++) {
        let sampleFace = textureLoad(positions, halfPixel * 2 + phaseOffset(samplePhase), 0).w;
        if (sampleFace != 0.0 && invalidated[u32(sampleFace) - 1u] != 0u) {
          stale = true;
          break;
        }
      }
    }
    if (!stale && previous.z != 0.0 && sameSurface && compatible(point, oldPoint, normal)) {
      return vec4f(mix(previous.xy, current, 0.25), point.w, 0);
    }
  }
  return vec4f(current, point.w, 0);
}

fn upsample(pixel: vec2i, point: vec4f, normal: vec3f) -> vec2f {
  let phase = phaseOffset(frame.control.y);
  let samplePosition = (vec2f(pixel - phase)) * 0.5;
  let base = vec2i(floor(samplePosition));
  let fraction = fract(samplePosition);
  let last = vec2i(textureDimensions(history)) - 1;
  var weightSum = 0.0;
  var result = vec2f(0);
  for (var y = 0; y <= 1; y++) {
    for (var x = 0; x <= 1; x++) {
      let offset = vec2i(x, y);
      let halfPixel = clamp(base + offset, vec2i(0), last);
      let candidate = textureLoad(positions, halfPixel * 2 + phase, 0);
      if (!compatible(point, candidate, normal)) { continue; }
      let bilinear = 1.0 - abs(fraction - vec2f(offset));
      let depth = abs(dot(point.xyz - candidate.xyz, frame.forward.xyz));
      let weight = max(0.001, bilinear.x * bilinear.y) / (1.0 + 10.0 * depth);
      result += textureLoad(history, halfPixel, 0).xy * weight;
      weightSum += weight;
    }
  }
  // Thin silhouettes can have no compatible half-resolution sample.
  if (weightSum == 0.0) { return vec2f(1); }
  return result / weightSum;
}

@compute @workgroup_size(64) fn updateCache(@builtin(global_invocation_id) invocation: vec3u) {
  if (invocation.x >= frame.control.w) { return; }
  let index = dirtyFaces[invocation.x];
  let face = faces[index];
  writeCache[index] = lighting(face.center.xyz, face.normal.xyz);
}

@fragment fn compose(@builtin(position) position: vec4f) -> @location(0) vec4f {
  let pixel = vec2i(position.xy);
  let point = textureLoad(positions, pixel, 0);
  if (point.w == 0.0) {
    let sky = mix(vec3f(0.65, 0.74, 0.79), vec3f(0.27, 0.43, 0.57), clamp(1.0 - position.y / frame.screen.y, 0, 1));
    return vec4f(sky, 1);
  }
  let index = u32(point.w) - 1u;
  let face = faces[index];
  let normal = face.normal.xyz;
  let palette = array<vec3f, 6>(vec3f(0), vec3f(0.65, 0.58, 0.45), vec3f(0.39, 0.43, 0.46),
    vec3f(0.52, 0.48, 0.40), vec3f(0.75, 0.38, 0.17), vec3f(0.88, 0.54, 0.24));
  let variation = 0.94 + 0.09 * fract(sin(dot(floor(face.center.xyz / pitch + 0.01), vec3f(12.9898, 65.39, 78.233))) * 43758.5453);
  let color = palette[u32(face.normal.w)] * variation;
  var intensity = 0.8;
  if (frame.control.x != 0u) {
    var lightFactors = vec2f(1);
    switch frame.control.x {
      case 1u: { lightFactors = lighting(point.xyz, normal); }
      case 2u, 4u: { lightFactors = upsample(pixel, point, normal); }
      default: { lightFactors = cache[index]; }
    }
    intensity = 0.12 + 0.28 * lightFactors.y + 2.2 * max(0.0, dot(normal, frame.sun.xyz)) * lightFactors.x;
  }
  return vec4f(clamp(color * intensity, vec3f(0), vec3f(1)), 1);
}
`;
}
