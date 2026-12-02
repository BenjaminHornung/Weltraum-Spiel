import type { TerrainSite } from "./terrains/sites";
import { sitePlantPalette } from "./sitePlants";
import { srgbToLinear } from "./colorSpace";

type Color = readonly [number, number, number];

// Appearance colors are linear RGB. Distances are in metres.
export interface BiomeAppearance {
  sun: readonly [number, number, number];
  haze: Color;
  hazeStart: number;
  hazeDensity: number;
  sand: Color;
  wetSand: Color;
  stoneTop: Color;
  stoneFace: Color;
  mineralGrain: Color;
  wetStone: Color;
  grassTips: Color;
  sunTint: Color;
  directIrradiance: number;
  ambientBase: Color;
  ambientOpen: Color;
  sky: { horizon: Color; low: Color; middle: Color; high: Color; cloudShade: Color; cloudBody: Color; cloudLit: Color };
  highland: Color;
  floorGrowth: Color;
  floorGrowthEdge: Color;
  shallowWater: Color;
  deepWater: Color;
  absorption: Color;
  waterLevel: number;
  cloudCover: number;
  sunGlow: number;
  groundSurface: "coast" | "uniform" | "materials";
  blockMaterials?: Record<string, Color>;
  blockEmission?: Record<string, Color>;
  uniformAlbedo?: Color;
  emission: Color;
  foliage: readonly Color[];
}

function vector(values: readonly number[]): Color {
  if (values.length !== 3 || !values.every(Number.isFinite)) throw new Error("Expected three finite components");
  return [values[0], values[1], values[2]];
}

function color(values: readonly number[]): Color {
  if (values.some(value => value < 0 || value > 1)) throw new Error("Color outside the RGB range");
  return vector(values);
}

function decodeDisplayColor(values: readonly number[]): Color {
  const [r, g, b] = color(values);
  return [srgbToLinear(r), srgbToLinear(g), srgbToLinear(b)];
}

export function siteAppearance(site: TerrainSite): BiomeAppearance {
  const { ground, water, sky, light, haze } = site;
  if (ground.surface !== "coast" && ground.surface !== "uniform" && ground.surface !== "materials") throw new Error(`Unknown ground surface: ${ground.surface}`);
  if (ground.surface === "materials" && (!ground.blockMaterials || !ground.blockMaterialNames)) throw new Error("Missing material palette");
  for (const id of Object.keys(ground.blockMaterials ?? {})) {
    const number = Number(id);
    if (!Number.isInteger(number) || number <= 0 || number >= 255 || String(number) !== id || !ground.blockMaterialNames?.[id]) {
      throw new Error(`Invalid terrain material ID: ${id}`);
    }
  }
  if (Object.keys(ground.blockEmission ?? {}).some(id => !ground.blockMaterials?.[id])) throw new Error("Unknown emissive material");
  const cloudCover = sky.cloudCover ?? 1;
  if (!(cloudCover >= 0 && cloudCover <= 1)) throw new Error("Invalid cloud cover");
  const directIrradiance = light.sunStrength ?? 1;
  if (!Number.isFinite(directIrradiance) || directIrradiance < 0) throw new Error("Invalid sun strength");
  if (ground.surface === "coast" && !water) throw new Error("Coastal shading requires a water level");
  if (ground.surface === "uniform" && !ground.albedo) throw new Error("Uniform shading requires a material albedo");
  if (!(haze.density >= 0 && Number.isFinite(haze.startMeters)) || !light.sun.some(Boolean)) throw new Error("Invalid haze or sun");
  const colors = ground.colors;
  return {
    groundSurface: ground.surface, uniformAlbedo: ground.surface === "materials"
      ? decodeDisplayColor(ground.albedo ?? colors.sand) : ground.albedo && decodeDisplayColor(ground.albedo),
    blockMaterials: ground.blockMaterials && Object.fromEntries(Object.entries(ground.blockMaterials).map(([id, value]) => [id, decodeDisplayColor(value)])),
    blockEmission: ground.blockEmission && Object.fromEntries(Object.entries(ground.blockEmission).map(([id, value]) => [id, color(value)])),
    emission: color(ground.emission), cloudCover, sunGlow: sky.sunGlow ?? .09,
    sun: vector(light.sun), sunTint: color(light.sunTint), directIrradiance,
    ambientBase: color(light.ambientBase), ambientOpen: color(light.ambientOpen),
    haze: decodeDisplayColor(haze.color), hazeStart: haze.startMeters, hazeDensity: haze.density,
    sky: { horizon: decodeDisplayColor(sky.horizon), low: decodeDisplayColor(sky.low),
      middle: decodeDisplayColor(sky.middle), high: decodeDisplayColor(sky.high),
      cloudShade: decodeDisplayColor(sky.cloudShade), cloudBody: decodeDisplayColor(sky.cloudBody), cloudLit: decodeDisplayColor(sky.cloudLit) },
    sand: decodeDisplayColor(colors.sand), wetSand: decodeDisplayColor(colors.wetSand),
    stoneTop: decodeDisplayColor(colors.stoneTop), stoneFace: decodeDisplayColor(colors.stoneFace),
    mineralGrain: decodeDisplayColor(colors.mineralGrain), wetStone: decodeDisplayColor(colors.wetStone), highland: decodeDisplayColor(colors.highland),
    grassTips: decodeDisplayColor(colors.grassTips), floorGrowth: decodeDisplayColor(colors.floorGrowth),
    floorGrowthEdge: decodeDisplayColor(colors.floorGrowthEdge),
    shallowWater: decodeDisplayColor(water?.shallow ?? [0,0,0]), deepWater: decodeDisplayColor(water?.deep ?? [0,0,0]),
    absorption: color(water?.absorption ?? [0,0,0]), waterLevel: water?.levelMeters ?? 0,
    foliage: [...site.groundcoverPalette, ...sitePlantPalette(site.plants)].map(decodeDisplayColor),
  };
}
