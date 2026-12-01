import catalog from "../city/city-block.json" with { type: "json" };

// Negative owner values encode city palette IDs in the common non-landscape pass.
export const cityColorWGSL = `
fn sceneColor(owner:f32, fallback:vec3f)->vec3f {
  switch i32(-owner) {
    ${catalog.materials.map(m => `case ${m.id}: { return vec3f(${m.rgb.map(v => (v/255).toFixed(8)).join(",")}); }`).join("\n")}
    default: { return fallback; }
  }
}`;
