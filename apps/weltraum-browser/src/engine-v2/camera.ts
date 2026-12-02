import { Vector3 } from "three";
import type { View } from "./renderer";
import type { TerrainKind } from "./protocol";
import { isTerrainSite, terrainSite } from "./terrains/sites";

const vertical = new Vector3(0, 1, 0);

export function initialView(terrain: TerrainKind = "sprengplatz", cameraId?: string | null, aspect = 16/9): View {
  const eye = new Vector3();
  const forward = new Vector3();
  let tangent = Math.tan(50 * Math.PI / 360);
  if (isTerrainSite(terrain)) {
    const site = terrainSite(terrain);
    const camera = cameraId && site.cameras && Object.hasOwn(site.cameras, cameraId) ? site.cameras[cameraId] : site.camera;
    eye.fromArray(camera.eye);
    forward.fromArray(camera.target).sub(eye);
    if (camera.verticalFovDegrees !== undefined) tangent = Math.tan(camera.verticalFovDegrees * Math.PI / 360);
    if (camera.horizontalFovDegrees !== undefined) tangent = Math.tan(camera.horizontalFovDegrees * Math.PI / 360) / aspect;
  } else switch (terrain) {
    case "halle":
      eye.set(-7, 5.5, -13);
      forward.set(10, 2.5, 8).sub(eye);
      break;
    case "turm":
      eye.set(4, 9, 27);
      forward.set(9.5, 5, 8.5).sub(eye);
      break;
    case "haufen":
      eye.set(16, 25, 17);
      forward.set(6, 3, 6).sub(eye);
      break;
    case "sprengplatz":
      eye.set(-5, 10, 5);
      forward.set(0.836193, -0.467588, 0.286606);
      break;
  }
  forward.normalize();
  const right = new Vector3().crossVectors(forward, vertical).normalize();
  const up = new Vector3().crossVectors(right, forward);
  return { eye, forward, right, up, tangent };
}

export function createCamera(canvas: HTMLCanvasElement, terrain: TerrainKind, click: (origin: Vector3, ray: Vector3) => void,
    cameraId?: string | null, initial?: View) {
  const aspect = () => canvas.clientWidth / Math.max(1, canvas.clientHeight);
  const view = initial ?? initialView(terrain, cameraId, aspect());
  if (isTerrainSite(terrain)) {
    const site = terrainSite(terrain);
    const pose = cameraId && site.cameras && Object.hasOwn(site.cameras, cameraId) ? site.cameras[cameraId] : site.camera;
    if (pose.horizontalFovDegrees !== undefined) {
      const halfWidth = Math.tan(pose.horizontalFovDegrees * Math.PI / 360);
      new ResizeObserver(() => { view.tangent = halfWidth / aspect(); }).observe(canvas);
    }
  }
  let yaw = Math.atan2(view.forward.x, -view.forward.z);
  let pitch = Math.asin(view.forward.y);
  const updateVectors = () => {
    view.forward.set(Math.sin(yaw) * Math.cos(pitch), Math.sin(pitch), -Math.cos(yaw) * Math.cos(pitch));
    view.right.crossVectors(view.forward, vertical).normalize();
    view.up.crossVectors(view.right, view.forward);
  };
  const keys = new Set<string>();
  const movementKeys = new Set(["KeyW", "KeyA", "KeyS", "KeyD", "ArrowUp", "ArrowDown", "ArrowLeft",
    "ArrowRight", "Space", "ShiftLeft", "ShiftRight"]);
  window.addEventListener("keydown", event => {
    if (document.activeElement !== canvas || !movementKeys.has(event.code)) return;
    event.preventDefault();
    keys.add(event.code);
  });
  window.addEventListener("keyup", event => keys.delete(event.code));
  window.addEventListener("blur", () => keys.clear());
  canvas.addEventListener("blur", () => keys.clear());
  canvas.addEventListener("contextmenu", event => event.preventDefault());
  canvas.addEventListener("pointerdown", event => {
    canvas.focus({ preventScroll: true });
    if (event.button === 2) canvas.setPointerCapture(event.pointerId);
  });
  canvas.addEventListener("pointermove", event => {
    if ((event.buttons & 2) === 0) return;
    yaw += event.movementX * 0.003;
    pitch = Math.min(1.55, Math.max(-1.55, pitch - event.movementY * 0.003));
    updateVectors();
  });
  canvas.addEventListener("click", event => {
    const { left, top, width, height } = canvas.getBoundingClientRect();
    const x = (2 * (event.clientX - left) / width - 1) * width / height * view.tangent;
    const y = (1 - 2 * (event.clientY - top) / height) * view.tangent;
    const ray = view.forward.clone().addScaledVector(view.right, x).addScaledVector(view.up, y).normalize();
    click(view.eye, ray);
  });

  function move(seconds: number) {
    if (!keys.size) return;
    const forward = Number(keys.has("KeyW") || keys.has("ArrowUp")) - Number(keys.has("KeyS") || keys.has("ArrowDown"));
    const side = Number(keys.has("KeyD") || keys.has("ArrowRight")) - Number(keys.has("KeyA") || keys.has("ArrowLeft"));
    const climb = Number(keys.has("Space")) - Number(keys.has("ShiftLeft") || keys.has("ShiftRight"));
    const movement = new Vector3().addScaledVector(view.forward, forward)
      .addScaledVector(view.right, side).addScaledVector(vertical, climb);
    view.eye.addScaledVector(movement.normalize(), Math.min(seconds, 0.1) * 6);
  }

  return { view, move };
}
