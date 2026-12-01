import { parseTerrainProfile } from "./terrainProfile";
import type { TerrainSite } from "./sites";

const profiles = import.meta.glob<unknown>("./*-profile.json", { eager: true, import: "default" });
const parsed = new Map<string, ReturnType<typeof parseTerrainProfile>>();

export function siteProfile(site: TerrainSite) {
  let profile = parsed.get(site.profile);
  if (!profile) {
    const data = profiles[`./${site.profile}.json`];
    if (!data) throw new Error(`Missing terrain profile: ${site.profile}`);
    profile = parseTerrainProfile(data);
    parsed.set(site.profile, profile);
  }
  return profile;
}
