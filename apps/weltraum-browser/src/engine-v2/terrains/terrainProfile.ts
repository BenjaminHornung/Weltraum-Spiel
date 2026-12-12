import lagoonData from "./lagune-profile.json" with { type: "json" };
import { cellMeters } from "../protocol.ts";

export interface RockProfile {
  angle: number;
  phase: number;
  power: number;
  shelf: number;
  levels: readonly number[];
  thresholds: readonly number[];
}

export type StratifiedTerrainProfile = Omit<typeof lagoonData, "kind" | "profiles"> & {
  kind: "stratified";
  profiles: Record<string, RockProfile>;
};

export interface SeededDesertProfile {
  kind: "desert-v1";
  rockMaterialId: number;
  sandMaterialId: number;
  coreMeters: number;
  blendMeters: number;
  floorMeters: number;
  sandDepthMeters: number;
  duneScaleMeters: number;
  duneAmplitudeMeters: number;
  rippleScaleMeters: number;
  rippleAmplitudeMeters: number;
  mesaSpacingMeters: number;
  mesaRadiusMeters: readonly [number, number];
  mesaHeightMeters: readonly [number, number];
  mesaStepMeters: number;
  mesaBandMeters: number;
  spireSpacingMeters: number;
  spireRadiusMeters: readonly [number, number];
  spireHeightMeters: readonly [number, number];
}

export interface MaterialBlockProfile {
  kind: "material-blocks";
  asset: string;
  worldOriginMeters: [number, number, number];
  heightfieldOriginMeters: [number, number];
  solidIds: number[];
  seedTerrain?: SeededDesertProfile;
}
export type TerrainProfile = StratifiedTerrainProfile | MaterialBlockProfile | { kind: "plane"; heightMeters: number };
export { blockTerrainAtlas, loadTerrainProfileAssets, terrainBounds, coreMaterialColumns } from "./materialTerrain.ts";

function record(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function invalid(field: string): never {
  throw new Error(`Invalid terrain profile field: ${field}`);
}

function cellValue(value: unknown, field: string, minimum: number) {
  if (typeof value !== "number" || !Number.isSafeInteger(value / cellMeters) || value < minimum) invalid(field);
  return value;
}

function cellRange(value: unknown, field: string): readonly [number, number] {
  if (!Array.isArray(value) || value.length !== 2) invalid(field);
  const [minimum, maximum] = value.map((item, index) => cellValue(item, `${field}[${index}]`, cellMeters));
  if (maximum < minimum) invalid(field);
  return [minimum, maximum];
}

function parseSeedTerrain(value: unknown): SeededDesertProfile {
  if (!record(value) || value.kind !== "desert-v1") invalid("seedTerrain.kind");
  const data: SeededDesertProfile = {
    kind: "desert-v1",
    rockMaterialId: typeof value.rockMaterialId === "number" ? value.rockMaterialId : invalid("seedTerrain.rockMaterialId"),
    sandMaterialId: typeof value.sandMaterialId === "number" ? value.sandMaterialId : invalid("seedTerrain.sandMaterialId"),
    coreMeters: cellValue(value.coreMeters, "seedTerrain.coreMeters", cellMeters),
    blendMeters: cellValue(value.blendMeters, "seedTerrain.blendMeters", cellMeters),
    floorMeters: cellValue(value.floorMeters, "seedTerrain.floorMeters", 0),
    sandDepthMeters: cellValue(value.sandDepthMeters, "seedTerrain.sandDepthMeters", cellMeters),
    duneScaleMeters: cellValue(value.duneScaleMeters, "seedTerrain.duneScaleMeters", cellMeters),
    duneAmplitudeMeters: cellValue(value.duneAmplitudeMeters, "seedTerrain.duneAmplitudeMeters", 0),
    rippleScaleMeters: cellValue(value.rippleScaleMeters, "seedTerrain.rippleScaleMeters", cellMeters),
    rippleAmplitudeMeters: cellValue(value.rippleAmplitudeMeters, "seedTerrain.rippleAmplitudeMeters", 0),
    mesaSpacingMeters: cellValue(value.mesaSpacingMeters, "seedTerrain.mesaSpacingMeters", cellMeters),
    mesaRadiusMeters: cellRange(value.mesaRadiusMeters, "seedTerrain.mesaRadiusMeters"),
    mesaHeightMeters: cellRange(value.mesaHeightMeters, "seedTerrain.mesaHeightMeters"),
    mesaStepMeters: cellValue(value.mesaStepMeters, "seedTerrain.mesaStepMeters", cellMeters),
    mesaBandMeters: cellValue(value.mesaBandMeters, "seedTerrain.mesaBandMeters", cellMeters),
    spireSpacingMeters: cellValue(value.spireSpacingMeters, "seedTerrain.spireSpacingMeters", cellMeters),
    spireRadiusMeters: cellRange(value.spireRadiusMeters, "seedTerrain.spireRadiusMeters"),
    spireHeightMeters: cellRange(value.spireHeightMeters, "seedTerrain.spireHeightMeters"),
  };
  if (data.coreMeters !== 64 || data.mesaRadiusMeters[0] <= 0 || data.spireRadiusMeters[0] <= 0) invalid("seedTerrain");
  return data;
}

// This block has a fixed layout except for the named rock profiles and the lengths of lists.
// Check scalar types recursively, using the shipped block for the field names and list element layouts.
function checkLayout(value: unknown, layout: unknown, field: string) {
  if (Array.isArray(layout)) {
    if (!Array.isArray(value)) invalid(field);
    for (const [index, item] of value.entries()) checkLayout(item, layout[0], `${field}[${index}]`);
  } else if (record(layout)) {
    if (!record(value)) invalid(field);
    for (const [key, shape] of Object.entries(layout)) checkLayout(value[key], shape, `${field}.${key}`);
  } else if (typeof value !== typeof layout || (typeof value === "number" && !Number.isFinite(value))) {
    invalid(field);
  }
}

export function parseTerrainProfile(value: unknown): TerrainProfile {
  if (!record(value)) invalid("profile");
  if (value.kind === "material-blocks") {
    if (typeof value.asset !== "string" || !/^[a-z0-9][a-z0-9-]*$/.test(value.asset)) invalid("asset");
    for (const [coordinates, length] of [[value.worldOriginMeters, 3], [value.heightfieldOriginMeters, 2]] as const) {
      if (!Array.isArray(coordinates) || coordinates.length !== length ||
          !coordinates.every(n => typeof n === "number" && Number.isSafeInteger(n / cellMeters))) invalid("origin");
    }
    if (!Array.isArray(value.solidIds) || !value.solidIds.length ||
        !value.solidIds.every(id => Number.isInteger(id) && id > 0 && id < 255)) invalid("solidIds");
    if (value.seedTerrain !== undefined) {
      const seedTerrain = parseSeedTerrain(value.seedTerrain);
      if (!value.solidIds.includes(seedTerrain.rockMaterialId) || !value.solidIds.includes(seedTerrain.sandMaterialId) ||
          seedTerrain.rockMaterialId === seedTerrain.sandMaterialId) invalid("seedTerrain.materialIds");
      return { ...value, seedTerrain } as unknown as MaterialBlockProfile;
    }
    return value as unknown as MaterialBlockProfile;
  }
  if (value.kind === "plane") {
    const height = value.heightMeters;
    if (typeof height !== "number" || !Number.isInteger(height / cellMeters) || height < 0 || height > 128 * cellMeters) {
      invalid("heightMeters");
    }
    return { kind: "plane", heightMeters: height };
  }
  if (value.kind !== "stratified") invalid("kind");
  const { profiles, ...fixedLayout } = lagoonData;
  checkLayout(value, fixedLayout, "profile");
  if (!record(value.profiles)) invalid("profiles");
  const [rockLayout] = Object.values(profiles);
  for (const [name, profile] of Object.entries(value.profiles)) checkLayout(profile, rockLayout, name);
  const data = value as StratifiedTerrainProfile;
  for (const [name, profile] of Object.entries(data.profiles)) {
    if (profile.power <= 0 || profile.shelf <= 0 || profile.levels.length !== profile.thresholds.length + 1 ||
        profile.thresholds.some((v, i, a) => i > 0 && v <= a[i - 1])) invalid(name);
  }
  for (const item of data.islands) {
    if (!Object.hasOwn(data.profiles, item.profile) || item.rx <= 0 || item.rz <= 0) invalid("islands");
    for (const cut of item.inlets) {
      if (cut.width <= 0 || (cut.mouthX === cut.tipX && cut.mouthZ === cut.tipZ)) invalid("inlets");
    }
  }
  for (const mound of [data.near.shape.firstLobe, data.near.shape.secondLobe,
    ...data.horizon.ridges, ...data.horizon.spires, ...data.horizon.peaks]) {
    if (mound.rx <= 0 || mound.rz <= 0) invalid("horizon");
  }
  if (data.near.blendStart < 0 || data.near.blendEnd <= data.near.blendStart) invalid("near.blendEnd");
  if (data.horizon.channelX === 0 || data.horizon.channelZ === 0 || data.horizon.bedThickness <= 0 ||
      data.horizon.bedThickness + data.horizon.bedVariation <= 0) invalid("horizon");
  for (const group of [data.near, data.horizon]) {
    for (const [key, v] of Object.entries(group)) if (record(v) && typeof v.scale === "number" && v.scale <= 0) invalid(key);
  }
  const r = data.rocks;
  for (const dimensions of [r.ledge, r.boulder]) {
    if (Object.values(dimensions).some(v => !Number.isSafeInteger(v) || v < 0)) invalid("rocks");
  }
  if (![r.minRow, r.maxRow, r.minColumn, r.maxColumn, r.wallMinX, r.wallMaxX, r.wallMinZ, r.wallMaxZ,
    r.spacing].every(Number.isSafeInteger) || r.spacing <= 0 || r.wallMaxX < r.wallMinX ||
    r.wallMaxZ < r.wallMinZ || r.maxRow < r.minRow || r.maxColumn < r.minColumn) invalid("rocks");
  return data;
}

export const lagoonProfile = { ...lagoonData, kind: "stratified" } satisfies StratifiedTerrainProfile;
