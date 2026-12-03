import { Vector3 } from "three";
import { cellMeters, type Changes } from "./protocol";
import type { View } from "./renderer";
import type { TerrainSite } from "./terrains/sites";
import cityCatalog from "./city/city-block.json" with { type: "json" };

// Canonical core IDs for worlds without a scene palette, in materials.json order.
export const coreColors = [
  "", "#80776a", "#65605c", "#aea294", "#a38a6a", "#a66e54", "#717a7d", "#8c8580", "#d9bd7a",
];
const rgb = (components: number[]) => `rgb(${components.join(",")})`;

type FlightSnapshot = Pick<Changes, "particlePositions" | "particleCellCounts" | "particleMaterialIds" | "particlePaletteIds">;

export function createParticles(canvas: HTMLCanvasElement, city: boolean, site?: TerrainSite) {
  const context = canvas.getContext("2d")!;
  let packets: FlightSnapshot | undefined;
  const point = new Vector3();
  let drawn = false;
  const sceneColors = new Map<number, string>();
  if (city) {
    for (const { id, rgb: components } of cityCatalog.materials) sceneColors.set(id, rgb(components));
  } else if (site?.ground.blockMaterials) {
    for (const [id, components] of Object.entries(site.ground.blockMaterials)) {
      sceneColors.set(Number(id), rgb(components.map(value => Math.round(value * 255))));
    }
  }

  function replace({ particlePositions, particleCellCounts, particleMaterialIds, particlePaletteIds }: FlightSnapshot) {
    packets = { particlePositions, particleCellCounts, particleMaterialIds, particlePaletteIds };
  }

  function render(view: View) {
    if (!drawn && !packets?.particleCellCounts.length) return;
    const width = canvas.clientWidth, height = canvas.clientHeight;
    const pixelRatio = window.devicePixelRatio;
    const pixelsWide = Math.round(width * pixelRatio), pixelsHigh = Math.round(height * pixelRatio);
    if (canvas.width !== pixelsWide) canvas.width = pixelsWide;
    if (canvas.height !== pixelsHigh) canvas.height = pixelsHigh;
    context.setTransform(pixelRatio, 0, 0, pixelRatio, 0, 0);
    context.clearRect(0, 0, width, height);
    drawn = false;
    if (!packets) return;
    const { particlePositions, particleCellCounts, particleMaterialIds, particlePaletteIds } = packets;
    for (const [index, cells] of particleCellCounts.entries()) {
      point.fromArray(particlePositions, index * 3).sub(view.eye);
      const depth = point.dot(view.forward);
      if (depth <= 0.08) continue;
      const scale = height / (2 * view.tangent * depth);
      const size = Math.cbrt(cells) * cellMeters * scale;
      const x = width / 2 + point.dot(view.right) * scale;
      const y = height / 2 - point.dot(view.up) * scale;
      const color = particlePaletteIds ? sceneColors.get(particlePaletteIds[index]) : coreColors[particleMaterialIds[index]];
      if (!color) throw new Error(`Missing particle color for material ${particleMaterialIds[index]}`);
      context.fillStyle = color;
      context.fillRect(x - size / 2, y - size / 2, size, size);
      drawn = true;
    }
  }
  return { replace, render };
}
