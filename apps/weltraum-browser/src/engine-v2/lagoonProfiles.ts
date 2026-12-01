// Profiles from Hestia_Terrain_Revision_2_2026-11-30.zip,
// results/lagoon_parameters.json. Heights are 0.125 m cells above sea level.
export const lagoonProfileWarpMeters = 4.5;

export interface RockProfile {
  angle: number;
  phase: number;
  power: number;
  shelf: number;
  levels: readonly number[];
  thresholds: readonly number[];
}

export const lagoonProfiles = {
  // Island 3
  westernShore: {
    angle: -.490242, phase: 3.074097, power: 2.499046, shelf: 27.841592,
    levels: [4, 10, 19, 28, 38, 46, 53, 59, 70, 75, 79],
    thresholds: [.093510, .190104, .242710, .269761, .300427, .331427, .355359, .378734, .405466, .440283],
  },
  // Lower beds of island 6 form the rear headland and its broad planting shelves.
  headland: {
    angle: -.280975, phase: 5.016774, power: 2.439493, shelf: 18.901951,
    levels: [4, 12, 19, 24, 35, 40, 51, 59, 67, 78, 82, 89, 97, 109, 113, 125, 129],
    thresholds: [.086686, .099173, .137150, .150577, .172032, .184542, .216698, .245633, .271046, .288541, .326348,
      .362544, .375026, .408622, .462642, .531456],
  },
  // Island 100
  easternShore: {
    angle: -.900325, phase: 4.517044, power: 3.302734, shelf: 21.417566,
    levels: [4, 8, 18, 24, 29, 38, 45, 52],
    thresholds: [.127060, .183854, .233504, .376634, .421825, .530968, .573048],
  },
  // Lower beds of island 101. The shallow crown leaves room for the separate rear shoulder.
  centralIsland: {
    angle: .640564, phase: .800712, power: 2.423060, shelf: 16.542785,
    levels: [4, 15, 22, 33, 37, 39, 41, 43],
    thresholds: [.100478, .158000, .246000, .354974, .49, .64, .76],
  },
  // Island 104
  easternIsland: {
    angle: -.796778, phase: .626589, power: 2.392408, shelf: 21.578164,
    levels: [4, 13, 22, 26, 30, 37, 46, 55, 60],
    thresholds: [.183788, .246583, .287045, .386396, .475961, .513718, .551070, .613869],
  },
  // Island 106
  centralLobe: {
    angle: -1.089331, phase: .873525, power: 3.100202, shelf: 30.606141,
    levels: [4, 14, 22, 27, 33, 39, 47],
    thresholds: [.183717, .255828, .313929, .395422, .443995, .495615],
  },
  // Rock bench 1000
  outerBench: {
    angle: 1.156634, phase: 1.470061, power: 3.179419, shelf: 9.844317,
    levels: [4, 12],
    thresholds: [.241606],
  },
  // Rock bench 1001
  foregroundBench: {
    angle: .455961, phase: 3.470238, power: 3.479432, shelf: 6.699681,
    levels: [4, 11, 16], thresholds: [.223979, .525913],
  },
  // Rock bench 1002
  innerBench: {
    angle: -.593416, phase: 4.114371, power: 3.101708, shelf: 9.337655,
    levels: [4, 8],
    thresholds: [.467560],
  },
} satisfies Record<string, RockProfile>;
