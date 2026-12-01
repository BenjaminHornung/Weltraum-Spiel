export type LagoonQuality = 1 | 2 | 3;

export const lagoonQualityProfiles = {
  1: { name: "Sparsam", lightStride: 4, shadowResolution: 1024 },
  2: { name: "Ausgewogen", lightStride: 2, shadowResolution: 2048 },
  3: { name: "Hoch", lightStride: 1, shadowResolution: 4096 },
  4: { name: "Reserviert" },
} as const;

export function requestedLagoonQuality(value: string | null): LagoonQuality | undefined {
  if (value === "1" || value === "2" || value === "3") return Number(value) as LagoonQuality;
}

// Leave frame time for presentation and CPU work. A move to full-resolution
// lighting also needs margin over the measured cost of the balanced profile.
export function qualityFromProbe(longestGpuMs: number): LagoonQuality {
  if (longestGpuMs <= 6) return 3;
  if (longestGpuMs > 12) return 1;
  return 2;
}
