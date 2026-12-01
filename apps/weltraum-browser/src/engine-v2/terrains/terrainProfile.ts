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
export interface MaterialBlockProfile {
  kind: "material-blocks";
  asset: string;
  worldOriginMeters: [number, number, number];
  heightfieldOriginMeters: [number, number];
  solidIds: number[];
}
export type TerrainProfile = StratifiedTerrainProfile | MaterialBlockProfile | { kind: "plane"; heightMeters: number };
export { blockTerrainAtlas, loadTerrainProfileAssets, terrainBounds, coreMaterialColumns } from "./materialTerrain.ts";

function record(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function invalid(field: string): never {
  throw new Error(`Invalid terrain profile field: ${field}`);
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
