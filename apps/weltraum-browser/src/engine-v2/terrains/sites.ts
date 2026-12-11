import catalog from "./sites.json" with { type: "json" };
export type TerrainSiteId = keyof typeof catalog;
type SiteRecord = typeof catalog.lagune;
type CameraPose = SiteRecord["camera"] & { horizontalFovDegrees?: number; verticalFovDegrees?: number };
export type TerrainSite = Omit<SiteRecord, "plants" | "water" | "ground" | "camera" | "cameras" | "sky" | "light"> & {
  plants: string | null;
  camera: CameraPose;
  cameras?: Record<string, CameraPose>;
  sky: SiteRecord["sky"] & { cloudCover?: number; sunGlow?: number };
  light: SiteRecord["light"] & { sunStrength?: number; sunAngularDiameterDegrees?: number };
  water: SiteRecord["water"] | null;
  ground: SiteRecord["ground"] & {
    albedo?: number[];
    blockMaterials?: Record<string, number[]>;
    blockMaterialNames?: Record<string, string>;
    blockEmission?: Record<string, number[]>;
  };
};

const records = import.meta.glob<TerrainSite>("./*-site.json", { eager: true, import: "default" });

export function isTerrainSite(id: string | null): id is TerrainSiteId {
  return id !== null && Object.hasOwn(catalog, id);
}

export function terrainSite(id: TerrainSiteId): TerrainSite {
  const entry = catalog[id];
  if (typeof entry !== "string") return entry;
  if (id === "lagune-zielbild") return {
    ...catalog.lagune, title: "Lagune Zielbild",
    camera: { eye: [10, 10.5, 3], target: [13, 6.4, 54], verticalFovDegrees: 48 },
  };
  const site = records[`./${entry}.json`];
  if (!site) throw new Error(`Missing terrain site: ${entry}`);
  return site;
}
