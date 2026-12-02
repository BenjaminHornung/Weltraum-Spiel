export function srgbToLinear(value: number): number {
  return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
}

export function srgbColorWGSL(r: number, g: number, b: number): string {
  return `vec3f(${[r, g, b].map(srgbToLinear).join(",")})`;
}
