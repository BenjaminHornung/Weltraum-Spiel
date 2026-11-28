import { sight, spansPerColumn, tileSize, tilesAcross, worldHalf } from "./scene.js";

const common = /* wgsl */ `
struct Frame {
  eye: vec4f,
  right: vec4f,
  up: vec4f,
  forward: vec4f,
  screen: vec4f,  // width, height, tangent of vertical half FOV, aspect
  state: vec4u,   // light level, frame serial, block revision, marker enabled
}
@group(0) @binding(0) var<uniform> frame: Frame;
const far = ${sight}.0;
const waterY = 12.0;
const lightDir = vec3f(-0.56464, 0.77629, -0.28232);

fn cameraRay(pixel: vec2f) -> vec3f {
  let ndc = pixel / frame.screen.xy * 2.0 - 1.0;
  return normalize(frame.forward.xyz + frame.right.xyz * ndc.x * frame.screen.z * frame.screen.w
    - frame.up.xyz * ndc.y * frame.screen.z);
}

@vertex fn fullScreen(@builtin(vertex_index) vertex: u32) -> @builtin(position) vec4f {
  return vec4f(array<vec2f, 3>(vec2f(-1,-1), vec2f(3,-1), vec2f(-1,3))[vertex], 0, 1);
}
`;

export const geometryShader = common + /* wgsl */ `
@group(0) @binding(1) var<storage, read> tiles: array<vec4u>;
@group(0) @binding(2) var<storage, read> columns: array<u32>;

struct Hit { t: f32, normal: vec3f, material: u32 }
const noHit = Hit(0, vec3f(0), 0);

fn trace(origin: vec3f, dir: vec3f, limit: f32) -> Hit {
  // Traverse coarse tiles first. Within a tile traverse its actual LOD columns.
  // Slab intersections recover all vertical faces, including gaps below canopies.
  let safeDir = select(select(vec3f(-0.000001), vec3f(0.000001), dir >= vec3f(0)),
    dir, abs(dir) > vec3f(0.000001));
  let inv = 1.0 / safeDir;
  let worldNear = (vec3f(-${worldHalf}.0, 0, -${worldHalf}.0) - origin) * inv;
  let worldFar = (vec3f(${worldHalf}.0, 512, ${worldHalf}.0) - origin) * inv;
  let enters = min(worldNear, worldFar);
  let exits = max(worldNear, worldFar);
  var t = max(0.0, max(enters.x, max(enters.y, enters.z)));
  let end = min(limit, min(exits.x, min(exits.y, exits.z)));
  var entryNormal = vec3f(0);
  if (t > 0.0) {
    if (enters.y >= max(enters.x, enters.z)) { entryNormal.y = -sign(safeDir.y); }
    else if (enters.x >= enters.z) { entryNormal.x = -sign(safeDir.x); }
    else { entryNormal.z = -sign(safeDir.z); }
  }

  for (var tileIndex = 0u; tileIndex < 160u && t < end; tileIndex++) {
    let point = origin.xz + t * safeDir.xz + 0.00016 * sign(safeDir.xz);
    let tile = clamp(vec2i(floor(point / ${tileSize}.0)) + vec2i(${tilesAcross / 2}),
      vec2i(0), vec2i(${tilesAcross - 1}));
    let tileStart = vec2f(tile) * ${tileSize}.0 - ${worldHalf}.0;
    let tileEdge = tileStart + select(vec2f(0), vec2f(${tileSize}.0), safeDir.xz > vec2f(0));
    let tileExit = (tileEdge - origin.xz) * inv.xz;
    let tileEnd = min(end, min(tileExit.x, tileExit.y));
    if (tileEnd <= t) { break; }
    let tileData = tiles[u32(tile.y) * ${tilesAcross}u + u32(tile.x)];
    let maxHeight = f32(tileData.z) * 0.125;

    if (min(origin.y + t * dir.y, origin.y + tileEnd * dir.y) <= maxHeight) {
      let side = tileData.y;
      let size = ${tileSize}.0 / f32(side);
      for (var i = 0u; i < 260u && t < tileEnd; i++) {
        let at = origin.xz + t * safeDir.xz + 0.00016 * sign(safeDir.xz);
        let cell = clamp(vec2i(floor((at - tileStart) / size)), vec2i(0), vec2i(i32(side) - 1));
        let edge = tileStart + (vec2f(cell) + select(vec2f(0), vec2f(1), safeDir.xz > vec2f(0))) * size;
        let crossing = (edge - origin.xz) * inv.xz;
        let next = min(tileEnd, min(crossing.x, crossing.y));
        let offset = tileData.x + (u32(cell.y) * side + u32(cell.x)) * ${spansPerColumn}u;
        var closest = next + 0.00001;
        var hit = noHit;
        for (var span = 0u; span < ${spansPerColumn}u; span++) {
          let packed = columns[offset + span];
          // The last slot is reserved for the edit and can follow empty slots.
          if (packed == 0u) { continue; }
          let bottom = f32(packed & 4095u) * 0.125;
          let top = f32((packed >> 12u) & 4095u) * 0.125;
          let y0 = (bottom - origin.y) * inv.y;
          let y1 = (top - origin.y) * inv.y;
          let entry = min(y0, y1);
          let exit = max(y0, y1);
          let distance = max(t, entry);
          if (distance < closest && distance < exit && distance < end) {
            closest = distance;
            let normal = select(entryNormal, vec3f(0, -sign(safeDir.y), 0), entry >= t);
            hit = Hit(distance, normal, packed >> 24u);
          }
        }
        if (hit.material != 0u) { return hit; }
        entryNormal = select(vec3f(0, 0, -sign(safeDir.z)), vec3f(-sign(safeDir.x), 0, 0), crossing.x < crossing.y);
        t = max(t + 0.00005, next);
      }
    }
    entryNormal = select(vec3f(0, 0, -sign(safeDir.z)), vec3f(-sign(safeDir.x), 0, 0), tileExit.x < tileExit.y);
    t = tileEnd;
  }
  return noHit;
}

fn materialColor(material: u32, point: vec3f, normal: vec3f) -> vec3f {
  let palette = array<vec3f, 9>(
    vec3f(.01), vec3f(.66,.48,.24), vec3f(.20,.36,.047), vec3f(.57,.46,.30),
    vec3f(.30,.18,.085), vec3f(.17,.32,.045), vec3f(.067,.26,.11),
    vec3f(.29,.43,.067), vec3f(.96,.23,.047));
  let grid = floor((point - normal * .007) * select(8.0, 2.0, distance(point, frame.eye.xyz) > 40.0));
  let key = dot(grid, vec3f(127.1, 311.7, 74.7));
  let variation = fract(sin(key) * 43758.5453);
  var color = palette[min(material, 8u)];
  if (material == 2u && normal.y < .5) {
    color = mix(color, palette[3], .78 + .08 * sin(point.y * 3.8));
  }
  return color * (.83 + .25 * variation);
}

fn shade(point: vec3f, n: vec3f, material: u32) -> vec3f {
  let albedo = materialColor(material, point, n);
  let light = .75 * max(0.0, dot(n, lightDir));
  let base = .32 + .17 * max(0.0, n.y);
  if (frame.state.x == 0u) {
    return albedo * (base + light);
  }
  let start = point + .028 * n;
  var direct = 0.0;
  if (light > 0.0 && trace(start, lightDir, 250.0).material == 0u) { direct = light; }
  let tangent = normalize(cross(n, select(vec3f(0,1,0), vec3f(1,0,0), abs(n.y) > .5)));
  let bitangent = cross(n, tangent);
  let aoA = trace(start, normalize(n + 1.4 * tangent + .58 * bitangent), 1.7);
  let aoB = trace(start, normalize(n - .81 * tangent - 1.4 * bitangent), 1.7);
  let ao = .18 * f32(u32(aoA.material != 0u) + u32(aoB.material != 0u));
  var indirect = vec3f(0);
  if (frame.state.x >= 2u) {
    let bounceDir = normalize(.53*n - .64*tangent + .56*bitangent);
    let bounce = trace(start, bounceDir, 14.0);
    if (bounce.material != 0u) {
      let bouncePoint = start + bounce.t * bounceDir;
      let bounceMaterial = materialColor(bounce.material, bouncePoint, bounce.normal);
      let cosine = max(0.0, dot(bounce.normal, lightDir));
      if (cosine > 0.0 && trace(bouncePoint + .028 * bounce.normal, lightDir, 250).material == 0u) {
        indirect = .34 * cosine * bounceMaterial;
      }
    }
  }
  return albedo * (vec3f(base * (1.0 - ao)) * vec3f(.77,.90,1.08)
    + direct * vec3f(1.04,1.0,.83) + indirect);
}

struct GBuffer { @location(0) color: vec4f, @location(1) depth: f32 }
struct MeshPixel {
  @builtin(position) clip: vec4f,
  @location(0) point: vec3f,
  @location(1) @interpolate(flat) surface: u32,
}
const normals = array<vec3f, 6>(
  vec3f(-1,0,0),vec3f(1,0,0),vec3f(0,-1,0),vec3f(0,1,0),vec3f(0,0,-1),vec3f(0,0,1));

@vertex fn meshVertex(
  @builtin(vertex_index) index: u32,
  @location(0) origin: vec3f,
  @location(1) face: vec3f
) -> MeshPixel {
  let corner = array<vec2f,6>(vec2f(0,0),vec2f(1,0),vec2f(0,1),vec2f(0,1),vec2f(1,0),vec2f(1,1));
  let surface = u32(face.z);
  let axis = (surface & 7u) / 2u;
  let uv = corner[index] * face.xy;
  var delta = vec3f(0, uv.y, uv.x);
  if (axis == 1u) { delta = vec3f(uv.x, 0, uv.y); }
  if (axis == 2u) { delta = vec3f(uv.x, uv.y, 0); }
  let point = origin + delta;
  let relative = point - frame.eye.xyz;
  let z = dot(relative, frame.forward.xyz);
  let clip = vec4f(dot(relative, frame.right.xyz) / (frame.screen.z * frame.screen.w),
    dot(relative, frame.up.xyz) / frame.screen.z, (z - .10) * (far / (far - .10)), z);
  return MeshPixel(clip, point, surface);
}

@fragment fn meshFragment(input: MeshPixel) -> GBuffer {
  let t = distance(input.point, frame.eye.xyz);
  let normal = normals[input.surface & 7u];
  if (t > far || dot(normal, input.point - frame.eye.xyz) >= 0.0) { discard; }
  return GBuffer(vec4f(shade(input.point, normal, input.surface >> 3u), 1), t);
}

@fragment fn rayFragment(@builtin(position) pixel: vec4f) -> GBuffer {
  let ray = cameraRay(pixel.xy);
  let hit = trace(frame.eye.xyz, ray, far);
  if (hit.material == 0u) { return GBuffer(vec4f(0), 0); }
  return GBuffer(vec4f(shade(frame.eye.xyz + hit.t * ray, hit.normal, hit.material), 1), hit.t);
}
`;

export const compositeShader = common + /* wgsl */ `
@group(0) @binding(1) var landColor: texture_2d<f32>;
@group(0) @binding(2) var landDepth: texture_2d<f32>;

fn noise2(p: vec2f) -> f32 {
  let cell = floor(p);
  let f = fract(p);
  let w = f * f * (3 - 2*f);
  let v = fract(sin(vec4f(0, 127.1, 311.7, 438.8) + dot(cell, vec2f(127.1,311.7))) * 43758.5453);
  return mix(mix(v.x,v.y,w.x),mix(v.z,v.w,w.x),w.y);
}

fn sky(ray: vec3f) -> vec3f {
  let horizon = vec3f(.53,.71,.78);
  let blue = vec3f(.10,.40,.77);
  var color = mix(horizon, blue, clamp(ray.y * 2.4, 0, 1));
  if (ray.y > .025) {
    let p = ray.xz / (ray.y + .12) * 2.1 + vec2f(3.1,1.2);
    let clouds = .58 * noise2(p) + .26 * noise2(p * 2.2) + .11 * noise2(p * 5.5) + .05 * noise2(p * 12.1);
    color = mix(color, vec3f(.95,.94,.88), smoothstep(.57,.68,clouds) * smoothstep(.03,.15,ray.y));
  }
  return color;
}

@fragment fn compose(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
  let marker = vec2u(pixel.xy);
  if (frame.state.w != 0u && marker.x < 128u && marker.y < 8u) {
    let bit = marker.x / 4u;
    let value = (frame.state.y & 65535u) | (min(frame.state.z, 255u) << 16u) | 0xA5000000u;
    return vec4f(vec3f(f32((value >> bit) & 1u)), 1);
  }
  let coord = vec2i(pixel.xy);
  let ray = cameraRay(pixel.xy);
  let t = textureLoad(landDepth, coord, 0).x;
  var color = sky(ray);
  if (t > 0.0) {
    color = textureLoad(landColor, coord, 0).rgb;
    let haze = 1.0 - exp(-t / 660.0);
    color = mix(color, vec3f(.49,.66,.73), .78 * haze);
  }
  if (ray.y < -0.001) {
    let waterT = (waterY - frame.eye.y) / ray.y;
    if (t > waterT && waterT < far) {
      let p = frame.eye.xyz + waterT * ray;
      let depth = (t - waterT) * -ray.y;
      let ripple = .64 + .15 * sin(p.x * 2.7 + sin(p.z * 2.1)) + .12 * sin(p.z * 5 + p.x * 3.2);
      let transmissivity = exp(-depth * .115);
      let reflection = .06 + .33 * pow(1.0 + ray.y, 5.0);
      color = mix(vec3f(.035,.42,.52) * ripple, color * vec3f(.51,.92,.94), transmissivity);
      color = mix(color, sky(reflect(ray, vec3f(0,1,0))), reflection);
      let shore = (1.0 - smoothstep(.035,.27,depth)) * (.17 + .15 * ripple);
      color = mix(color, vec3f(.73,.90,.83), shore);
    }
  }
  return vec4f(pow(max(vec3f(0), color), vec3f(1.0 / 2.2)), 1);
}
`;
