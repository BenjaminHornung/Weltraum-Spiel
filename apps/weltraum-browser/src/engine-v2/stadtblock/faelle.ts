import { Vector3 } from "three";
import { cellMeters, type Cell, type ScheduledEdit } from "../protocol";
import type { View } from "../renderer";

/** Fixed destruction cases of the city block. Coordinates are cells; every sphere uses impulse 2. */
export interface CityCase {
  object: string;
  shots: { step: number; cell: Cell; radius: number }[];
  /** Planned length of the run. F4 continues until no body is awake, at most `limitSteps`. */
  steps: number;
  limitSteps: number;
  /** Fixed camera: view target in cells and distance in metres. */
  focus: Cell;
  distance: number;
}

const shots = (radius: number, ...list: [number, Cell][]) => list.map(([step, cell]) => ({ step, cell, radius }));

export const cityCases = {
  F1: { object: "Wohnhaus a", steps: 600, limitSteps: 600, focus: [72, 24, 52], distance: 22,
    shots: shots(8, [30, [72, 24, 52]]) },
  F2: { object: "Wohnhaus b", steps: 900, limitSteps: 900, focus: [204, 22, 64], distance: 30,
    shots: shots(6, [30, [176, 22, 52]], [90, [204, 22, 52]], [150, [232, 22, 52]], [210, [176, 22, 76]], [270, [204, 22, 76]]) },
  F3: { object: "Kugeltank", steps: 900, limitSteps: 900, focus: [434, 24, 183], distance: 22,
    shots: shots(6, [30, [421, 24, 183]], [90, [447, 24, 183]]) },
  F4: { object: "Viadukt", steps: 900, limitSteps: 3600, focus: [238, 40, 266], distance: 40,
    shots: shots(10, [30, [238, 40, 266]]) },
  F5: { object: "Containerstapel", steps: 900, limitSteps: 900, focus: [388, 22, 428], distance: 30,
    shots: shots(14, [30, [388, 22, 412]], [90, [388, 22, 443]]) },
  F6: { object: "Werkhalle", steps: 900, limitSteps: 900, focus: [432, 22, 60], distance: 42,
    shots: shots(6, [30, [394, 22, 60]], [90, [432, 22, 60]], [150, [470, 22, 60]]) },
} as const satisfies Record<string, CityCase>;
export type CityCaseId = keyof typeof cityCases;
export const cityImpulse = 2;
export const cityRestSteps = 120;

export function isCityCase(value: string | null): value is CityCaseId {
  return value !== null && Object.hasOwn(cityCases, value);
}

export function cityScheduledEdits(id: CityCaseId): ScheduledEdit[] {
  return cityCases[id].shots.map(({ step, cell, radius }) =>
    ({ kind: "sphere", cell: [...cell], radius, impulse: cityImpulse, step }) as ScheduledEdit);
}

function viewToward(eye: Vector3, target: Vector3, tangent: number): View {
  const forward = target.clone().sub(eye).normalize();
  const right = forward.clone().cross(new Vector3(0, 1, 0)).normalize();
  return { eye, forward, right, up: right.clone().cross(forward), tangent };
}

/** Overview of the whole block (64 m x 16 m x 64 m), or the fixed close camera of one case. */
export function cityView(id?: CityCaseId, aspect = 16 / 9): View {
  const direction = new Vector3(-0.6, 0.5, -1).normalize();
  if (id) {
    const { focus, distance } = cityCases[id];
    const target = new Vector3(...focus).multiplyScalar(cellMeters);
    return viewToward(target.clone().addScaledVector(direction, distance), target, Math.tan(50 * Math.PI / 360));
  }
  const center = new Vector3(32, 6, 32);
  const view = viewToward(center.clone().addScaledVector(new Vector3(-0.72, 0.82, -1).normalize(), 92), center, 1);
  let tangent = 0;
  for (const x of [0, 64]) for (const y of [0, 16]) for (const z of [0, 64]) {
    const ray = new Vector3(x, y, z).sub(view.eye);
    const depth = ray.dot(view.forward);
    tangent = Math.max(tangent, Math.abs(ray.dot(view.up)) / depth, Math.abs(ray.dot(view.right)) / depth / aspect);
  }
  view.tangent = 1.1 * tangent;
  return view;
}
