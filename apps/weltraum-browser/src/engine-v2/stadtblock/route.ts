import { Vector3 } from "three";
import stack from "../city/container-stack.json" with { type: "json" };
import scalarModule from "../city/scalar/hestia_core.js?url";
import scalarWasm from "../city/scalar/hestia_core_bg.wasm?url";
import simdModule from "../city/simd/hestia_core.js?url";
import simdWasm from "../city/simd/hestia_core_bg.wasm?url";
import "../sprengplatz.css";
import type { View } from "../renderer";
import { buildCityMesh, fetchCityBlockBytes, type CityMesh } from "./stadtblock";
import { exhibitOrigin, type CityScene } from "./cityDraw";
import type { CityIdleStep, CityViewStart, CityViewUpdate } from "./cityView.worker";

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
interface ToyCore {
  default(): Promise<unknown>;
  ToyContainer: new(bytes: Uint8Array) => ToyContainer;
}
interface Graphics {
  adapterInfo: unknown;
  canRender(): boolean;
  render(view: View, options: { recordGpuTime: boolean }): { done: Promise<unknown>; gpu?: Promise<{frameMs:number}> };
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
  const exhibit = params.get("greifer") === "1";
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
    if (mode === "container" && !exhibit) continue;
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
  status.textContent = exhibit ? "Lade Containerexponat …" : "Lade Stadt aus dem Simulationskern …";
  panel.append(title,standing,choices);
  if (exhibit) panel.append(release,rotate);
  panel.append(instructions,status);
  root.append(canvas,panel);
  document.body.replaceChildren(root);

  const variant = params.get("simd") === "0" ? "scalar" : "simd";
  let mode: CameraMode = "overview", frames = 0, renderedStep = 0, stopped = false, raf = 0;
  let action: "push" | "rotateAndRelease" | undefined, showReleasePose = false;
  let graphics: Graphics | undefined, toy: ToyContainer | undefined, cityWorker: Worker | undefined;
  const measure = params.get("measure") === "1";
  let renderedCamera: CameraMode | undefined;
  const stepSamples: { step: number; coreMs: number; callMs: number }[] = [];
  let fault: string | undefined, view: View | undefined;
  let city: { occupiedCells: number; step: number } | undefined;
  let cityStepPending = false;
  const idleSamples: CityIdleStep[] = [];
  const gpuFrames: {frame:number;step:number;frameMs:number|null}[] = [];
  let pendingGpuFrames = 0;
  function snapshot() {
    return { state:root.dataset.state, error:fault, frames, renderedStep, renderedCamera, camera:mode, eye:view?.eye.toArray(),
      projection:view && { forward:view.forward.toArray(), right:view.right.toArray(), up:view.up.toArray(),
        tangent:view.tangent, aspect:canvas.clientWidth/Math.max(1,canvas.clientHeight) },
      adapter:graphics?.adapterInfo, variant, city, exhibitOrigin:exhibit ? exhibitOrigin : undefined,
      stepSamples:stepSamples.slice(), idleSamples:idleSamples.slice(), gpuFrames:gpuFrames.slice(), pendingGpuFrames,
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
    cityWorker?.terminate();
    cityWorker = undefined;
    canvas.inert = true;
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
    let mesh: CityMesh, close: ReturnType<typeof framing> | undefined;
    const toyCells: Uint8Array[] = [], toyMaterials: Uint8Array[] = [];
    if (exhibit) {
      const coreUrl = new URL(`${import.meta.env.BASE_URL}engine-v2/${variant}/hestia_core.js`,location.href);
      const [bytes, stackResponse, module] = await Promise.all([fetchCityBlockBytes(),
        fetch(new URL("../city/container-stack.bin",import.meta.url)),import(/* @vite-ignore */ coreUrl.href) as Promise<ToyCore>]);
      if (!stackResponse.ok) throw new Error(`Containerstapel: HTTP ${stackResponse.status}`);
      const stackBytes = new Uint8Array(await stackResponse.arrayBuffer());
      await module.default();
      if (stopped) return;
      mesh = buildCityMesh(bytes,[0,0,0],true,new Set(Object.values(stack.cityPlacement.groupMap)));
      toy = new module.ToyContainer(stackBytes);
      for (let i=0;i<toy.instanceCount;i++) {
        toyCells.push(toy.cells(i));
        toyMaterials.push(toy.materials(i));
      }
      if (toyCells.length!==stack.groupCount || toy.cellCount!==stack.occupiedVoxels ||
          toyCells.reduce((count,row)=>count+row.length/3,0) !== toy.cellCount) {
        throw new Error("Kerngeometrie des Stapels unvollständig.");
      }
      const [min,max] = stack.cityPlacement.occupiedBounds.map(row=>row.map(v=>v*stack.cellMeters));
      close = framing(min,max,new Vector3(.65,.62,1));
      standing.textContent = "Containerexponat · Stadtgeometrie als Kulisse";
    } else {
      const worker = new Worker(new URL("./cityView.worker.ts",import.meta.url),{type:"module"});
      cityWorker = worker;
      const update = await new Promise<Extract<CityViewUpdate,{type:"ready"}>>((resolve,reject) => {
        worker.onmessage = ({ data }: MessageEvent<CityViewUpdate>) => {
          if (data.type === "ready") resolve(data);
          else if (data.type === "error") reject(new Error(data.message));
        };
        worker.onerror = event => {
          event.preventDefault();
          reject(new Error(event.message || "Der Stadt-Worker konnte nicht geladen werden."));
        };
        const [module, wasm] = variant === "scalar" ? [scalarModule,scalarWasm] : [simdModule,simdWasm];
        const start: CityViewStart = { moduleUrl:new URL(module,location.href).href, wasmUrl:new URL(wasm,location.href).href, measure };
        worker.postMessage(start);
      });
      if (stopped) return;
      mesh = update.mesh;
      city = { occupiedCells:update.occupiedCells, step:update.step };
      worker.onerror = event => fail(event.message || "Stadt-Worker beendet.");
      worker.onmessage = ({ data }: MessageEvent<CityViewUpdate>) => {
        if (stopped || !city) return;
        if (data.type === "error") return fail(data.message);
        if (data.type !== "advanced") return fail("Unerwartete Antwort des Stadt-Workers.");
        city.step = data.step;
        idleSamples.push(...data.samples);
        cityStepPending = false;
      };
      standing.textContent = "Standprüfung der Ausgangsszene bestanden.";
    }
    const session = await graphicsFactory(canvas,{city:mesh,toyCells,toyMaterials},fail);
    if (stopped) { session.dispose(); return; }
    graphics = session;
    if (toy) for (let i=0;i<toy.instanceCount;i++) session.updateToyPose(i,toy.pose(i));
    const overview = framing([...mesh.originMeters],mesh.dimensionsCells.map((v,axis)=>mesh.originMeters[axis]+v*mesh.cellMeters),new Vector3(-.72,.82,-1));
    const flyStart = (close ?? overview).view;
    const fly = cameraFactory(canvas,viewToward(flyStart.eye.clone(),flyStart.eye.clone().add(flyStart.forward)));
    view = overview.view;
    root.dataset.state = "ready";
    standing.hidden = false;
    status.textContent = toy ? "Der Stapel steht bereit." : "Stadtansicht bereit.";
    release.disabled = rotate.disabled = !toy;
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
      if (stopped || !graphics) return;
      try {
        const dt = document.hidden ? 0 : Math.min(.1, Math.max(0,(now-before)/1000));
        before = now;
        if (mode === "free") fly.move(dt);
        const aspect = Math.max(1, canvas.clientWidth) / Math.max(1, canvas.clientHeight);
        overview.view.tangent = 1.10 * Math.max(overview.vertical, overview.horizontal / aspect);
        if (close) close.view.tangent = 1.35 * Math.max(close.vertical, close.horizontal / aspect);
        view = mode === "free" ? fly.view : mode === "container" && close ? close.view : overview.view;
        if (cityWorker && !document.hidden) {
          carry = Math.min(0.1, carry + dt);
          const steps = Math.floor(carry * 60);
          if (!cityStepPending && steps > 0) {
            cityStepPending = true;
            carry -= steps / 60;
            cityWorker.postMessage(steps);
          }
        }
        if (toy?.released && !toy.settled && !showReleasePose) {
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
        if (!settled && toy?.settled) {
          settled = true;
          status.textContent = "Stapel zur Ruhe gekommen.";
        }
        if (!document.hidden && graphics.canRender()) {
          const step = toy?.stepCount ?? city?.step ?? 0;
          const recordGpuTime = measure && !!city && step >= 1 && step <= 120;
          const frame = graphics.render(view,{recordGpuTime});
          void frame.done.catch(error => fail(String(error)));
          frames++;
          if (recordGpuTime) {
            const sample: {frame:number; step:number; frameMs:number|null} = {frame:frames, step, frameMs:null};
            gpuFrames.push(sample);
            if (frame.gpu) {
              pendingGpuFrames++;
              void frame.gpu.then(times => { sample.frameMs = times.frameMs; })
                .catch(error => fail(String(error))).finally(() => pendingGpuFrames--);
            }
          }
          renderedStep = step;
          renderedCamera = mode;
          showReleasePose = false;
        }
        raf = requestAnimationFrame(frame);
      } catch (error) { fail(String(error)); }
    }
    raf = requestAnimationFrame(frame);
  } catch (error) { fail(String(error)); }
}
