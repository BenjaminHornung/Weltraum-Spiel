import type { Page } from "@playwright/test";

export async function installLightParity(page: Page, omitBodyHits: boolean) {
  await page.addInitScript(omitBodyHits => {
    const original = GPUDevice.prototype.createShaderModule;
    GPUDevice.prototype.createShaderModule = function (descriptor) {
      if (descriptor.label !== "Sprengplatz") return original.call(this, descriptor);
      function replace(code: string, before: string, after: string) {
        if (!code.includes(before)) throw new Error(`Light parity entry missing: ${before}`);
        return code.replace(before, () => after);
      }
      let code = descriptor.code;
      if (omitBodyHits) code = replace(code, "if (node.item != innerNode) {", "if (false) {");
      code = replace(code, "fn occluded(", "fn occludedTree(");
      code = replace(code, "fn invalidatedAt(", "fn invalidatedTree(");
      code = replace(code, "@fragment fn halfLight(@builtin(position) pixel: vec4f) -> @location(0) u32",
        "fn calculateHalfLight(pixel: vec4f) -> u32");
      const sampleLighting = "let light = lighting(point.xyz, textureLoad(normals, sample, 0).xyz);";
      code = replace(code, sampleLighting, sampleLighting + "\n    word |= 1u << (22u + slot);");
      code = replace(code, "let factors = reconstructLight(pixel, point, surface);", `let factors = reconstructLight(pixel, point, surface);
        let parity = textureLoad(history, pixel / 2, 0).x;
        let phase = u32(pixel.x & 1) | (u32(pixel.y & 1) << 1u);
        let recomputed = (parity & (1u << (22u + phase))) != 0u;
        let stale = frame.control.w != 0.0 && !recomputed &&
          (lightSlot(parity, phase) & lightValidBit) != 0u && scanDirtyBounds(point, inverseDirection(frame.sun.xyz));
        if (mismatch || stale || (parity & (1u << 20u)) != 0u) { return vec4f(1, 0, 1, 1); }
        if (referenceBodyHit || (parity & (1u << 21u)) != 0u) { return vec4f(0, 1, 1, 1); }`);
      code += /* wgsl */ `
        var<private> mismatch: bool;
        var<private> referenceBodyHit: bool;

        fn scanBodies(point: vec3f, direction: vec3f, range: f32) -> bool {
          if (occupied(point / pitch, direction, range / pitch, terrainSize, true, 0u)) { return true; }
          if (frame.control.z == 0.0) { return false; }
          let inverse = inverseDirection(direction);
          for (var i = 0u; i < u32(frame.control.z) * 2u - 1u; i++) {
            let node = bodyBounds[i];
            if (node.item == innerNode || !rayHitsBox(point, inverse, node.low, node.high, range)) { continue; }
            let body = bodies[node.item];
            let inverseRotation = vec4f(-body.rotation.xyz, body.rotation.w);
            let localOrigin = rotate(point - body.origin.xyz, inverseRotation) - body.gridMin.xyz;
            if (occupied(localOrigin / pitch, rotate(direction, inverseRotation),
                range / pitch, body.grid.xyz, false, body.grid.w)) {
              referenceBodyHit = true;
              return true;
            }
          }
          return false;
        }

        fn occluded(point: vec3f, direction: vec3f, range: f32) -> bool {
          let indexed = occludedTree(point, direction, range);
          let reference = scanBodies(point, direction, range);
          mismatch = mismatch || indexed != reference;
          return indexed;
        }

        fn scanDirtyBounds(point: vec4f, sunInverse: vec3f) -> bool {
          if (point.w == 0.0) { return false; }
          for (var i = 0u; i < u32(frame.control.w) * 2u - 1u; i++) {
            let node = invalidated[i];
            if (node.item != innerNode && affected(point.xyz, sunInverse, node)) { return true; }
          }
          return false;
        }

        fn invalidatedAt(point: vec4f, sunInverse: vec3f) -> bool {
          let indexed = invalidatedTree(point, sunInverse);
          let reference = scanDirtyBounds(point, sunInverse);
          mismatch = mismatch || indexed != reference;
          return indexed;
        }

        @fragment fn halfLight(@builtin(position) pixel: vec4f) -> @location(0) u32 {
          let value = calculateHalfLight(pixel);
          // Bits 0–19 hold light, 20–21 flag parity/body hits and 22–25 identify freshly traced slots.
          return value | select(0u, 1u << 20u, mismatch) | select(0u, 1u << 21u, referenceBodyHit);
        }
      `;
      return original.call(this, { ...descriptor, code });
    };
  }, omitBodyHits);
}

export async function countParityPixels(page: Page, image: Buffer) {
  return page.evaluate(async base64 => {
    const png = new Image();
    png.src = `data:image/png;base64,${base64}`;
    await png.decode();
    const canvas = document.createElement("canvas");
    canvas.width = png.width;
    canvas.height = png.height;
    const context = canvas.getContext("2d")!;
    context.drawImage(png, 0, 0);
    const { data } = context.getImageData(0, 0, png.width, png.height);
    let mismatches = 0, bodyHits = 0;
    for (let i = 0; i < data.length; i += 4) {
      if (data[i] === 255 && data[i + 1] === 0 && data[i + 2] === 255) mismatches++;
      if (data[i] === 0 && data[i + 1] === 255 && data[i + 2] === 255) bodyHits++;
    }
    return { mismatches, bodyHits };
  }, image.toString("base64"));
}
