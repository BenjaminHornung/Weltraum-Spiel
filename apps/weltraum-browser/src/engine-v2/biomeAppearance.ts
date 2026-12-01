import { lagoonWaterY } from "./lagoonTerrain";
import { lagoonModelPalette } from "./lagoonPlantModels";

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
  foliage: readonly Color[];
}

export const lagoonGroundcoverPalette: readonly Color[] = [
    [0.55,0.43,0.21], [0.70,0.57,0.28], [0.15,0.31,0.13],
    [0.34,0.44,0.13], [0.48,0.58,0.16], [0.30,0.56,0.58], [0.46,0.68,0.70],
    [0.96,0.36,0.04], [1,0.65,0.11], [0.04,0.55,0.51], [0.29,0.81,0.63],
    [0.15,0.45,0.27], [0.48,0.65,0.29], [0.44,0.20,0.48], [0.74,0.38,0.51],
];

export const lagoonAppearance: BiomeAppearance = {
  sun: [0.52, 0.76, -0.39],
  haze: [0.39, 0.69, 0.92],
  hazeStart: 40,
  hazeDensity: 0.0042,
  sand: [0.94, 0.87, 0.75],
  wetSand: [0.86, 0.81, 0.70],
  stoneTop: [0.97, 0.90, 0.72],
  stoneFace: [0.89, 0.78, 0.57],
  mineralGrain: [0.68,0.60,0.48],
  wetStone: [0.43,0.43,0.38],
  grassTips: [0.66,0.68,0.19],
  sunTint: [0.95, 0.92, 0.84],
  ambientBase: [0.27, 0.26, 0.32],
  ambientOpen: [0.29, 0.26, 0.30],
  sky: { horizon: [0.74,0.91,0.99], low: [0.55,0.83,0.99], middle: [0.44,0.77,0.99], high: [0.28,0.63,0.95],
    cloudShade: [0.56,0.78,0.97], cloudBody: [0.91,0.97,0.99], cloudLit: [0.96,0.99,1] },
  highland: [0.52, 0.58, 0.30],
  floorGrowth: [0.12, 0.34, 0.30],
  floorGrowthEdge: [0.43, 0.70, 0.54],
  shallowWater: [0.30, 0.80, 0.74],
  deepWater: [0.10, 0.45, 0.65],
  absorption: [0.55, 0.20, 0.10],
  waterLevel: lagoonWaterY,
  foliage: [...lagoonGroundcoverPalette, ...lagoonModelPalette],
};
