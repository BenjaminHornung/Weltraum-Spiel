import { Vector3 } from "three";
import stack from "../city/container-stack.json" with { type: "json" };
import "../sprengplatz.css";
import type { View } from "../renderer";
import { buildCityMesh, fetchCityBlockBytes } from "./stadtblock";
import { exhibitOrigin, type CityScene } from "./cityDraw";

interface ToyContainer {
  release(): void;
  rotateAndRelease(): void;
  step(): void;
  pose(index: number): Float32Array;
  cells(index: number): Uint8Array;
  materials(index: number): Uint8Array;
  readonly instanceCount: number;
  free(): void;
  readonly stepCount: number;
  readonly stepMs: number;
  readonly cellCount: number;
  readonly released: boolean;
  readonly moving: boolean;
  readonly settled: boolean;
  readonly particleCells: number;
}
interface CityCore {
  default(): Promise<unknown>;
  validateVoxelScene(bytes: Uint8Array): boolean;
  validateCityStandingRule(bytes: Uint8Array): boolean;
  ToyContainer: new(bytes: Uint8Array) => ToyContainer;
}
interface Graphics {
  adapterInfo: unknown;
  canRender(): boolean;
  render(view: View, options: { recordGpuTime: false }): { done: Promise<unknown> };
  updateToyPose(index: number, pose: Float32Array): void;
  dispose(): void;
}
type GraphicsFactory = (canvas: HTMLCanvasElement, scene: CityScene, fail: (message: string) => void) => Promise<Graphics>;
type CameraFactory = (canvas: HTMLCanvasElement, initial: View) => { view: View; move(seconds: number): void };
type CameraMode = "overview" | "container" | "free";

function viewToward(eye: Vector3, target: Vector3): View {
  const forward = target.clone().sub(eye).normalize();
  const right = forward.clone().cross(new Vector3(0,1,0)).normalize();
  return { eye, forward, right, up: right.clone().cross(forward), tangent: Math.tan(50*Math.PI/360) };
}

function framing(min: number[], max: number[], direction: Vector3) {
  const center = new Vector3().fromArray(min).lerp(new Vector3().fromArray(max),.5);
  const diagonal = new Vector3().fromArray(min).distanceTo(new Vector3().fromArray(max));
  const eye = center.clone().add(direction.normalize().multiplyScalar(diagonal));
  const view = viewToward(eye,center);
  let vertical = 0, horizontal = 0;
  for (const x of [min[0],max[0]]) for (const y of [min[1],max[1]]) for (const z of [min[2],max[2]]) {
    const ray = new Vector3(x,y,z).sub(eye);
    const depth = ray.dot(view.forward);
    vertical = Math.max(vertical, Math.abs(ray.dot(view.up)) / depth);
    horizontal = Math.max(horizontal, Math.abs(ray.dot(view.right)) / depth);
  }
  return { view, vertical, horizontal };
}

export async function startStadtblock(params: URLSearchParams, graphicsFactory: GraphicsFactory, cameraFactory: CameraFactory) {
  const root = document.createElement("main");
  root.className = "sprengplatz";
  root.dataset.state = "loading";
  const canvas = document.createElement("canvas");
  canvas.setAttribute("aria-label","Stadtblock");
  canvas.tabIndex = 0;
  canvas.inert = true;
  const panel = document.createElement("section");
  panel.className = "sprengplatz-controls";
  const title = document.createElement("h1");
  title.textContent = "Stadtblock";
  const release = document.createElement("button");
  release.textContent = "Stapel anstoßen";
  release.disabled = true;
  const rotate = document.createElement("button");
  rotate.textContent = "Stapel drehen und loslassen";
  rotate.disabled = true;
  const modes = new Map<CameraMode, HTMLButtonElement>();
  const choices = document.createElement("div");
  choices.setAttribute("role","group");
  choices.setAttribute("aria-label","Kamera");
  for (const [mode, label] of [["overview","Übersicht"],["container","Container ansehen"],["free","Freie Kamera"]] as const) {
    const control = document.createElement("button");
    control.textContent = label;
    control.disabled = true;
    control.setAttribute("aria-pressed",String(mode === "overview"));
    choices.append(control);
    modes.set(mode,control);
  }
  const instructions = document.createElement("p"), status = document.createElement("output");
  const standing = document.createElement("p");
  standing.hidden = true;
  status.setAttribute("aria-live","polite");
  status.textContent = "Lade Stadtblock und Simulationskern …";
  panel.append(title,standing,choices,release,rotate,instructions,status);
  root.append(canvas,panel);
  document.body.replaceChildren(root);

  const variant = params.get("simd") === "0" ? "scalar" : "simd";
  const coreUrl = new URL(`${import.meta.env.BASE_URL}engine-v2/${variant}/hestia_core.js`,location.href);
  let mode: CameraMode = "overview", frames = 0, renderedStep = 0, stopped = false, raf = 0;
  let action: "push" | "rotateAndRelease" | undefined, showReleasePose = false;
  let graphics: Graphics | undefined, toy: ToyContainer | undefined;
  const measure = params.get("measure") === "1";
  let renderedCamera: CameraMode | undefined;
  const stepSamples: { step: number; coreMs: number; callMs: number }[] = [];
  let coreSupported: boolean | undefined, fault: string | undefined, view: View | undefined;
  let standingRulePassed: boolean | undefined;
  function snapshot() {
    return { state:root.dataset.state, error:fault, frames, renderedStep, renderedCamera, camera:mode, eye:view?.eye.toArray(),
      projection:view && { forward:view.forward.toArray(), right:view.right.toArray(), up:view.up.toArray(),
        tangent:view.tangent, aspect:canvas.clientWidth/Math.max(1,canvas.clientHeight) },
      adapter:graphics?.adapterInfo, variant, coreSupported, standingRulePassed, exhibitOrigin,
      stepSamples:stepSamples.slice(),
      toy:toy && { action, released:toy.released, moving:toy.moving, settled:toy.settled, step:toy.stepCount,
        cells:toy.cellCount, particleCells:toy.particleCells, instances:toy.instanceCount,
        poses:Array.from({length:toy.instanceCount},(_,i)=>Array.from(toy!.pose(i))) } };
  }
  if (measure) {
    Object.defineProperty(window,"__stadtblock",{configurable:true,get:snapshot});
  }
  function stop() {
    stopped = true;
    cancelAnimationFrame(raf);
    release.disabled = true;
    rotate.disabled = true;
    for (const button of modes.values()) button.disabled = true;
    graphics?.dispose();
    graphics = undefined;
    toy?.free();
    toy = undefined;
  }
  function fail(message: string) {
    if (stopped) return;
    fault = message;
    root.dataset.state = "error";
    status.textContent = message;
    stop();
  }
  window.addEventListener("pagehide",stop,{once:true});
  window.addEventListener("pageshow",event => { if (event.persisted) location.reload(); });
  try {
    const [bytes, stackResponse, module] = await Promise.all([fetchCityBlockBytes(),
      fetch(new URL("../city/container-stack.bin",import.meta.url)),import(/* @vite-ignore */ coreUrl.href) as Promise<CityCore>]);
    if (!stackResponse.ok) throw new Error(`Containerstapel: HTTP ${stackResponse.status}`);
    const stackBytes = new Uint8Array(await stackResponse.arrayBuffer());
    await module.default();
    if (stopped) return;
    const cityBytes = new Uint8Array(bytes);
    coreSupported = module.validateVoxelScene(cityBytes);
    if (!coreSupported) throw new Error("Stadtblock enthält eine Gruppe ohne Verbindung zum Boden.");
    standingRulePassed = module.validateCityStandingRule(cityBytes);
    standing.textContent = standingRulePassed
      ? "Standregel der Ausgangsszene bestanden. Der Containerstapel ist beweglich."
      : "Geometrievorschau · Standregel der Stadt nicht bestanden. Nur der Containerstapel wird simuliert.";
    standing.hidden = false;
    const mesh = buildCityMesh(bytes,[0,0,0],true,new Set(Object.values(stack.cityPlacement.groupMap)));
    toy = new module.ToyContainer(stackBytes);
    const toyCells = Array.from({length:toy.instanceCount},(_,i)=>toy!.cells(i));
    const toyMaterials = toyCells.map((_,i)=>toy!.materials(i));
    if (toyCells.length!==stack.groupCount || toy.cellCount!==stack.occupiedVoxels ||
        toyCells.reduce((count,row)=>count+row.length/3,0) !== toy.cellCount) {
      throw new Error("Kerngeometrie des Stapels unvollständig.");
    }
    const session = await graphicsFactory(canvas,{city:mesh,toyCells,toyMaterials},fail);
    if (stopped) { session.dispose(); return; }
    graphics = session;
    for (let i=0;i<toy.instanceCount;i++) session.updateToyPose(i,toy.pose(i));
    const [min,max] = stack.cityPlacement.occupiedBounds.map(row=>row.map(v=>v*stack.cellMeters));
    const close = framing(min,max,new Vector3(.65,.62,1));
    const overview = framing([0,0,0],mesh.dimensionsCells.map(v=>v*mesh.cellMeters),new Vector3(-.72,.82,-1));
    const fly = cameraFactory(canvas,viewToward(close.view.eye.clone(),close.view.eye.clone().add(close.view.forward)));
    view = overview.view;
    root.dataset.state = "ready";
    status.textContent = "Der Stapel steht bereit.";
    release.disabled = false;
    rotate.disabled = false;
    for (const [next,button] of modes) {
      button.disabled = false;
      button.onclick = () => {
        mode = next;
        canvas.inert = next !== "free";
        for (const [key,control] of modes) control.setAttribute("aria-pressed",String(key === next));
        instructions.textContent = next === "free" ? "WASD bewegen · rechte Maustaste umsehen · Leertaste/Shift steigen und sinken" : "";
        if (next === "free") canvas.focus();
      };
    }
    function activate(selected: "push" | "rotateAndRelease") {
      if (!toy || toy.released) return;
      if (selected === "push") toy.release();
      else toy.rotateAndRelease();
      if (!toy.released) return;
      action = selected;
      release.disabled = rotate.disabled = true;
      showReleasePose = selected === "rotateAndRelease";
      if (showReleasePose) for (let i=0;i<toy.instanceCount;i++) session.updateToyPose(i,toy.pose(i));
      status.textContent = showReleasePose ? "Stapel gedreht und losgelassen." : "Stapel angestoßen.";
    }
    release.onclick = () => activate("push");
    rotate.onclick = () => activate("rotateAndRelease");
    let before = performance.now(), carry = 0, settled = false;
    function frame(now: number) {
      if (stopped || !toy || !graphics) return;
      try {
        const dt = document.hidden ? 0 : Math.min(.1, Math.max(0,(now-before)/1000));
        before = now;
        if (mode === "free") fly.move(dt);
        const aspect = Math.max(1, canvas.clientWidth) / Math.max(1, canvas.clientHeight);
        overview.view.tangent = 1.10 * Math.max(overview.vertical, overview.horizontal / aspect);
        close.view.tangent = 1.35 * Math.max(close.vertical, close.horizontal / aspect);
        view = mode === "free" ? fly.view : mode === "overview" ? overview.view : close.view;
        if (toy.released && !toy.settled && !showReleasePose) {
          carry += dt;
          while (carry >= 1/60 && !toy.settled) {
            const start = measure ? performance.now() : 0;
            toy.step();
            if (measure) {
              const callMs = performance.now() - start;
              stepSamples.push({step:toy.stepCount,coreMs:toy.stepMs,callMs});
            }
            carry -= 1/60;
          }
          for (let i=0; i<toy.instanceCount; i++) graphics.updateToyPose(i,toy.pose(i));
        }
        if (!settled && toy.settled) {
          settled = true;
          status.textContent = "Stapel zur Ruhe gekommen.";
        }
        if (!document.hidden && graphics.canRender()) {
          void graphics.render(view,{recordGpuTime:false}).done.catch(error => fail(String(error)));
          frames++;
          renderedStep = toy.stepCount;
          renderedCamera = mode;
          showReleasePose = false;
        }
        raf = requestAnimationFrame(frame);
      } catch (error) { fail(String(error)); }
    }
    raf = requestAnimationFrame(frame);
  } catch (error) { fail(String(error)); }
}
