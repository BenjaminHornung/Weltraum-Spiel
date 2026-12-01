import type { TerrainSite } from "./terrains/sites";
import { sitePlantPalette } from "./sitePlants";

type Color = readonly [number, number, number];

// Scene data in display RGB, distances in metres. All biomes use the same shading equations.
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
    groundSurface: ground.surface, uniformAlbedo: ground.surface === "materials" ? color(ground.albedo ?? colors.sand) : ground.albedo && color(ground.albedo),
    blockMaterials: ground.blockMaterials && Object.fromEntries(Object.entries(ground.blockMaterials).map(([id, value]) => [id, color(value)])),
    blockEmission: ground.blockEmission && Object.fromEntries(Object.entries(ground.blockEmission).map(([id, value]) => [id, color(value)])),
    emission: color(ground.emission), cloudCover, sunGlow: sky.sunGlow ?? .09,
    sun: vector(light.sun), sunTint: color(light.sunTint), directIrradiance,
    ambientBase: color(light.ambientBase), ambientOpen: color(light.ambientOpen),
    haze: color(haze.color), hazeStart: haze.startMeters, hazeDensity: haze.density,
    sky: { horizon: color(sky.horizon), low: color(sky.low), middle: color(sky.middle), high: color(sky.high),
      cloudShade: color(sky.cloudShade), cloudBody: color(sky.cloudBody), cloudLit: color(sky.cloudLit) },
    sand: color(colors.sand), wetSand: color(colors.wetSand), stoneTop: color(colors.stoneTop), stoneFace: color(colors.stoneFace),
    mineralGrain: color(colors.mineralGrain), wetStone: color(colors.wetStone), highland: color(colors.highland),
    grassTips: color(colors.grassTips), floorGrowth: color(colors.floorGrowth), floorGrowthEdge: color(colors.floorGrowthEdge),
    shallowWater: color(water?.shallow ?? [0,0,0]), deepWater: color(water?.deep ?? [0,0,0]),
    absorption: color(water?.absorption ?? [0,0,0]), waterLevel: water?.levelMeters ?? 0,
    foliage: [...site.groundcoverPalette.map(color), ...sitePlantPalette(site.plants)],
  };
}
