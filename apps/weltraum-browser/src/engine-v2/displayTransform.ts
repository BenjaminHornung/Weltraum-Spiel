// Hestia reference renderer, results/camera.json and hestia_pt_v2.cpp.
export const exposureEV = -0.5;

const referenceToneCurve = /* wgsl */ `
fn toneCurve(x: vec3f) -> vec3f {
  return clamp(x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14), vec3f(0), vec3f(1));
}`;

// Khronos PBR Neutral. The colour chart keeps the original reference transform.
const neutral = /* wgsl */ `
fn neutralTone(rgb: vec3f) -> vec3f {
  let x = min(rgb.r,min(rgb.g,rgb.b));
  let c = rgb - select(.04, x - 6.25*x*x, x < .08);
  let peak = max(c.r,max(c.g,c.b));
  if (peak < .76) { return c; }
  let compressed = 1. - .24*.24/(peak - .52);
  let desaturation = 1. - 1./(1. + .15*(peak-compressed));
  return mix(c*(compressed/peak), vec3f(compressed), desaturation);
}`;

export const displayShader = /* wgsl */ `
struct Vertex {
  @builtin(position) position: vec4f,
  @location(0) uv: vec2f,
}
@vertex fn fullScreen(@builtin(vertex_index) i: u32) -> Vertex {
  let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  return Vertex(vec4f(uv * vec2f(2, -2) + vec2f(-1, 1), 0, 1), uv);
}

@group(0) @binding(0) var scene: texture_2d<f32>;
override exposureEV: f32;
override reference: bool;
${referenceToneCurve}
${neutral}

// The attachment's sRGB view performs the final IEC transfer and UNORM quantization.
@fragment fn display(vertex: Vertex) -> @location(0) vec4f {
  let radiance = textureLoad(scene, vec2i(vertex.position.xy), 0).rgb;
  let light = max(vec3f(0), radiance) * exp2(exposureEV);
  if (reference) { return vec4f(toneCurve(light),1); }
  return vec4f(neutralTone(light),1);
}

@fragment fn chart(vertex: Vertex) -> @location(0) vec4f {
  let tile = min(vec2u(vertex.uv * vec2f(13, 2)), vec2u(12, 1));
  let index = tile.x + tile.y * 13u;
  let grays = array<f32, 20>(0, .001, .0031308, .006, .012, .018, .03, .05, .09, .125,
    .18, .25, .36, .5, .72, 1, 1.5, 2, 4, 16);
  if (index < 20u) { return vec4f(vec3f(grays[index]), 1); }
  let colors = array<vec3f, 6>(vec3f(1,.18,.03), vec3f(.03,1,.18), vec3f(.18,.03,1),
    vec3f(.03,1,1), vec3f(1,.03,1), vec3f(1,1,.03));
  return vec4f(colors[index - 20u], 1);
}`;
