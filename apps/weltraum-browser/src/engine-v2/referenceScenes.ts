interface ReferenceScene {
  terrainId: number;
  name: string;
  supportGroups: number;
  view: "halle" | "turm";
  center: [number, number, number];
  distance: number;
}

export const referenceScenes = {
  referenzhalle:     { terrainId: 6,  name: "Referenzhalle",       supportGroups: 4, view: "halle", center: [10.25, 2, 7.25], distance: 10 },
  referenzturm:      { terrainId: 7,  name: "Referenzturm",        supportGroups: 4, view: "turm",  center: [9, 3, 7],        distance: 12 },
  referenzhaus:      { terrainId: 8,  name: "Referenzhaus",        supportGroups: 4, view: "halle", center: [9.75, 2.5, 7.25], distance: 10 },
  referenzbruecke:   { terrainId: 9,  name: "Referenzbrücke",      supportGroups: 4, view: "halle", center: [11.75, 2, 6.75], distance: 12 },
  referenzbogen:     { terrainId: 10, name: "Treppenbogen",        supportGroups: 2, view: "halle", center: [10.75, 2.5, 6.5], distance: 10 },
  referenzueberhang: { terrainId: 11, name: "Referenzüberhang",    supportGroups: 3, view: "halle", center: [11, 2, 6.75],    distance: 10 },
  hohlturm:          { terrainId: 12, name: "Hohlturm",            supportGroups: 2, view: "turm",  center: [11.5, 4.5, 8.5], distance: 27 },
  hanghaus:          { terrainId: 13, name: "Haus am Hang",        supportGroups: 1, view: "halle", center: [9.75, 3, 7.25], distance: 10 },
  felsueberhang:     { terrainId: 14, name: "Felsüberhang",        supportGroups: 1, view: "halle", center: [10.5, 1.75, 7], distance: 10 },
  felsbruecke:       { terrainId: 15, name: "Brücke zwischen Felsen", supportGroups: 2, view: "halle", center: [11, 1.5, 6.75], distance: 11 },
} satisfies Record<string, ReferenceScene>;

export type ReferenceSceneKind = keyof typeof referenceScenes;

export function isReferenceScene(name: string | null): name is ReferenceSceneKind {
  return name !== null && Object.hasOwn(referenceScenes, name);
}
