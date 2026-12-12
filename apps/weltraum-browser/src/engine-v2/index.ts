import { createCamera } from "./camera";
import type { EnvironmentInput, EnvironmentOutput, EnvironmentReport } from "./umwelt/umwelt.worker";
import { WaterView } from "./umwelt/waterView";
import { AirView } from "./umwelt/airView";
import { RainView } from "./umwelt/rainView";
import { WeatherView,weatherOptions } from "./umwelt/weatherView";
import { isReferenceScene, referenceScenes } from "./referenceScenes";
import { clockMs, plannedMinimumTimeScale, type Changes, type EngineEdit, type HaufenCount, type TerrainEdit,
  type TerrainKind, type TimeScaleSample, type WorkerCommand, type WorkerUpdate } from "./protocol";
import { createRenderer, type GpuTimes, type LightProfile } from "./renderer";
import { TerrainProjection } from "./terrain";
import { isTerrainSite, terrainSite } from "./terrains/sites";
import { lagoonQualityProfiles, qualityFromProbe, requestedLagoonQuality, type LagoonQuality } from "./lagoonQuality";
import { cityRestSteps, cityScheduledEdits, cityCases, cityView, isCityCase, type CityCaseId } from "./stadtblock/faelle";
import { chooseEngineCore, supportsCoreSimd, type CoreChoice } from "./coreSelection";
import "./sprengplatz.css";

type StepSample = Pick<Extract<WorkerUpdate, { type: "step" }>, "report" | "startedAt" | "endedAt" | "edits"> &
  { receivedAt: number; changes: { blocks: number; createdBodies: number; removedBodies: number; particles: number } };

export interface FrameSample {
  frame: number;
  step: number;
  editSteps: number[];
  changedSteps: number[];
  animationAt: number;
  renderStartedAt: number;
  submittedAt: number;
  cpuIntervalMs: number | null;
  cpuWorkMs: number;
  completedAt?: number;
  gpu?: GpuTimes;
  gpuReadAt?: number;
  skipped: { throttle: number; gpuBusy: number; longestRafGapMs: number };
  shown: { step: number; toSubmitMs: number; toDoneMs?: number; framesToSubmit: number; targetSlotsToSubmit?: number }[];
}

export interface EngineV2Measurement {
  umwelt?: EnvironmentReport[];
  adapter?: Awaited<ReturnType<typeof createRenderer>>["adapterInfo"];
  queueLimit: 1 | 2;
  coreMemoryBytes?: number;
  core?: CoreChoice;
  lagoon?: ReturnType<Awaited<ReturnType<typeof createRenderer>>["lagoonStats"]>;
  quality?: { requested: string | null; effective: LagoonQuality; reason: "address" | "gpu-probe" | "no-gpu-timing"; probeGpuMs: number[] };
  cameraPosition?: number[];
  steps: StepSample[];
  frames: FrameSample[];
  timeScale: TimeScaleSample[];
  plannedMinimumTimeScale: number;
  repeatedPresents?: { submittedAt: number; completedAt?: number }[];
  inputs: (EngineEdit & { at: number })[];
  fatal?: string;
}

declare global {
  interface Window {
    __engineV2?: EngineV2Measurement;
    __engineV2Diagnostic?: {
      timerThrottle?: boolean; omitDynamicProjection?: boolean; lightProfile?: LightProfile; gpuLoad?: number; queueLimit?: 1 | 2;
    };
  }
}

export async function startEngineV2(params: URLSearchParams) {
  const route = params.get("engineV2");
  const colorChart = params.get("pruefbild") === "1";
  // The container exhibit keeps its own static city route. The city world itself runs on the normal engine below.
  if (route === "stadtblock" && params.get("greifer") === "1") {
    const { startStadtblock } = await import("./stadtblock/route");
    return startStadtblock(params, async (canvas, mesh, fail) => {
      const renderer = await createRenderer(canvas, params.get("measure") === "1", fail,
        "high-performance", false, { colorChart }, undefined, undefined, mesh);
      renderer.updateTerrain(new TerrainProjection());
      return renderer;
    }, (canvas, initial) => createCamera(canvas, "sprengplatz", () => {}, undefined, initial));
  }
  const building = params.get("bauwerk");
  const terrain: TerrainKind = route === "einsturz"
    ? (isReferenceScene(building) || building === "haus" || building === "turm" || building === "platte" ? building : "halle") :
    route === "haufen" || route === "stadtblock" || isTerrainSite(route) ? route : "sprengplatz";
  const city = terrain === "stadtblock";
  // `stadtfall` only exists in measurements: F1..F6 are the fixed destruction cases, "ruhe" is the untouched check.
  const caseParam = params.get("measure") === "1" && city ? params.get("stadtfall") : null;
  const cityCase: CityCaseId | undefined = isCityCase(caseParam) ? caseParam : undefined;
  const siteId = isTerrainSite(terrain) ? terrain : undefined;
  const site = siteId && terrainSite(siteId);
  const seedParam = params.get("seed");
  const siteSeed = seedParam && /^\d{1,10}$/.test(seedParam) && Number(seedParam) <= 0xffffffff
    ? Number(seedParam) : site?.defaultSeed;
  const reference = isReferenceScene(terrain) ? referenceScenes[terrain] : undefined;
  const name = isTerrainSite(terrain) ? terrainSite(terrain).title : isReferenceScene(terrain) ? referenceScenes[terrain].name :
    { sprengplatz: "Sprengplatz", haufen: "Haufen", stadtblock: "Stadtblock", halle: "Halle", turm: "Turm", haus: "Haus", platte: "Platte" }[terrain];
  const structure = route === "einsturz";
  const count = Number(params.get("count"));
  const haufenCount: HaufenCount = terrain === "haufen" && (count === 400 || count === 800) ? count : 200;
  const root = document.createElement("main");
  root.className = "sprengplatz";
  const canvas = document.createElement("canvas");
  canvas.tabIndex = 0;
  canvas.setAttribute("aria-label", name);
  const panel = document.createElement("section");
  panel.className = "sprengplatz-controls";
  const title = document.createElement("h1");
  title.textContent = name;
  const help = document.createElement("p");
  help.textContent = "WASD bewegen · Leertaste / Umschalt Höhe · Rechts ziehen dreht" +
    (terrain === "sprengplatz" || site || city ? " · X wechselt Modus · Linksklick ändert Gelände"
      : reference ? " · X entfernt das gewählte Auflager"
      : terrain === "haus" ? " · X sprengt eine Erdgeschossseite" : structure ? " · X löst die Explosion aus" : "");
  const mode = document.createElement("button");
  mode.type = "button";
  const support = reference ? document.createElement("select") : undefined;
  if (support && reference) {
    support.setAttribute("aria-label", "Auflager");
    for (let index = 0; index < reference.supportGroups; index++) {
      support.add(new Option(`Auflager ${index + 1}`, String(index)));
    }
  }
  const wallHole = terrain === "haus" ? document.createElement("button") : undefined;
  if (wallHole) {
    wallHole.type = "button";
    wallHole.textContent = "Wandloch sprengen";
  }
  const status = document.createElement("output");
  status.setAttribute("role", "status");
  status.textContent = "Lade WebGPU und Simulationskern …";
  panel.append(title);
  if (support) panel.append(support);
  if (terrain !== "haufen") panel.append(mode);
  if (wallHole) panel.append(wallHole);
  panel.append(help, status);
  root.append(canvas, panel);
  document.body.replaceChildren(root);
  canvas.focus();

  const measure = params.get("measure") === "1";
  const exportLandMask = measure && params.get("landmaske") === "1";
  const diagnostic = measure ? window.__engineV2Diagnostic : undefined;
  const queueLimit = diagnostic?.queueLimit ?? (site ? 1 : 2);
  const measurement: EngineV2Measurement | undefined = measure
    ? { steps: [], frames: [], inputs: [], timeScale: [], plannedMinimumTimeScale, queueLimit } : undefined;
  if (measurement) window.__engineV2 = measurement;
  const targetFps = Number(params.get("fps"));
  const frameInterval = Number.isFinite(targetFps) && targetFps > 0 ? 1000 / targetFps : 0;
  // The old direct path is available in measurements for a like-for-like control.
  const cacheScene = frameInterval > 0 && !(measurement && params.get("present") === "standard");
  const repeatedPresents: EngineV2Measurement["repeatedPresents"] = measurement && cacheScene ? [] : undefined;
  if (measurement && repeatedPresents) measurement.repeatedPresents = repeatedPresents;

  let failed = false;
  let worker: Worker | undefined;
  let environment: Worker | undefined;
  const fail = (message: string) => {
    failed = true;
    worker?.terminate();
    environment?.terminate();
    status.textContent = message;
    root.dataset.state = "error";
    if (measurement) measurement.fatal = message;
  };
  const projection = new TerrainProjection(city);
  let selected: TerrainEdit["kind"] = site || city ? "sphere" : "grenade";
  const sendEdit = (edit: EngineEdit) => {
    if (!worker || root.dataset.state !== "ready") return false;
    measurement?.inputs.push({ ...edit, at: clockMs() });
    worker.postMessage({ type: "edit", ...edit } satisfies WorkerCommand);
    return true;
  };
  const setMode = () => {
    mode.textContent = { grenade: "Granate (M)", cut: "Einzelschnitt (S)", sphere: "Kugelexplosion" }[selected];
  };
  if (support) mode.textContent = "Auflager entfernen";
  else if (structure) mode.textContent = terrain === "haus" ? "Erdgeschossseite sprengen" : "Explosion auslösen";
  else setMode();
  if (wallHole) wallHole.onclick = () => {
    if (!sendEdit({ kind: "house-wall-hole" })) return;
    mode.disabled = true;
    wallHole.disabled = true;
    canvas.focus();
  };
  mode.onclick = () => {
    if (support) {
      const option = support.selectedOptions[0];
      if (!option || option.disabled || !sendEdit({ kind: "remove-support", index: Number(option.value) })) return;
      option.disabled = true;
      const next = Array.from(support.options).find(candidate => !candidate.disabled);
      if (next) support.value = next.value;
      else support.disabled = mode.disabled = true;
    } else if (structure) {
      if (!sendEdit({ kind: "structure-blast" })) return;
      mode.disabled = true;
      if (wallHole) wallHole.disabled = true;
    } else {
      selected = selected === "grenade" ? "cut" : selected === "cut" ? "sphere" : "grenade";
      setMode();
    }
    canvas.focus();
  };
  window.addEventListener("keydown", event => {
    if (terrain !== "haufen" && event.code === "KeyX" && !event.repeat) mode.click();
  });
  const cameraTerrain = reference?.view ?? (terrain === "haus" ? "sprengplatz" : terrain === "platte" ? "halle" : terrain);
  const camera = createCamera(canvas, cameraTerrain, (origin, ray) => {
    if (terrain !== "sprengplatz" && !site && !city) return;
    const cell = projection.pick(origin, ray);
    if (cell) sendEdit({ kind: selected, cell });
  }, params.get("kamera"), city ? cityView(cityCase) : undefined);
  if (reference) {
    camera.view.eye.set(...reference.center).addScaledVector(camera.view.forward, -reference.distance);
  } else if (terrain === "haus") {
    camera.view.eye.set(12, 3, 9).addScaledVector(camera.view.forward, -22);
  } else if (terrain === "haufen" && haufenCount !== 200) {
    const center = haufenCount === 400 ? 8 : 10;
    camera.view.eye.set(center, center / 2, center).addScaledVector(camera.view.forward, -4.3 * center);
  }

  try {
    const lagoon = Boolean(site);
    const qualityParam = params.get("qualitaet");
    const forcedQuality = lagoon ? requestedLagoonQuality(qualityParam) : undefined;
    const autoQuality = lagoon && forcedQuality === undefined;
    let quality = forcedQuality ?? 2;
    const makeRenderer = (level: LagoonQuality, probeQuality = false) => createRenderer(canvas, measure, fail,
      params.get("gpu") === "arc" ? undefined : "high-performance", cacheScene,
      { ...diagnostic, queueLimit, quality: level, probeQuality, colorChart, referenceCurve: params.get("kurve") === "referenz", effects:params },
      siteId ? siteSeed : undefined, siteId, undefined, city);
    let renderer = await makeRenderer(quality, autoQuality);
    if (measurement) {
      measurement.adapter = renderer.adapterInfo;
      if (lagoon) Object.defineProperties(measurement, {
        lagoon: { enumerable: true, get: () => renderer.lagoonStats() },
        cameraPosition: { enumerable: true, get: () => camera.view.eye.toArray() },
      });
    }
    const createWorker = () => new Worker(new URL("./simulation.worker.ts", import.meta.url), { type: "module" });
    const simd = params.get("simd") !== "0" && supportsCoreSimd();
    const wasmVariant = simd ? "simd" : "scalar";
    const coreUrl = (variant: string) => new URL(
      `${import.meta.env.BASE_URL}engine-v2/${variant}/hestia_core.js`, location.href).href;
    const serialUrl = coreUrl(wasmVariant), threadedUrl = coreUrl(`threaded-${wasmVariant}`);
    const { choice, clearCache } = await chooseEngineCore(createWorker, { serialUrl, threadedUrl }, simd, params.get("kernThreads"));
    let core = choice;
    let coreReady = false;
    if (failed) return;
    const requestedBudget = Number(params.get("workBudget"));
    const workBudgetMs = terrain === "sprengplatz" && measurement && requestedBudget >= 0.25 && requestedBudget <= 12
      ? requestedBudget : undefined;
    const options: WorkerCommand = {
      type: "start",
      wasmUrl: serialUrl,
      terrain, haufenCount, workBudgetMs, measure: Boolean(measurement), seed: siteId ? siteSeed : undefined,
    };
    if (measurement && city && caseParam) {
      const rest = caseParam === "ruhe";
      Object.assign(options, rest ? { scheduledEdits: [], stateHashStep: cityRestSteps }
        : cityCase ? { scheduledEdits: cityScheduledEdits(cityCase), stateHashStep: cityCases[cityCase].steps } : {},
        { manualSteps: params.get("stadtschritt") === "hand" });
      // The core hash of the next step, for runs whose end is only known afterwards (F4).
      Reflect.set(window, "__stadtblockCapture", () => worker!.postMessage({ type: "capture-replay" }));
      Reflect.set(window, "__stadtblockStep", () => worker!.postMessage({ type: "advance-step" }));
    }
    const bodyChanges: Changes[] = [];
    // The automatic quality probe may replace its GPU device before the first presented frame.
    const pendingParticles: Parameters<typeof renderer.addParticles>[] = [];
    const editsForNextFrame: StepSample[] = [];
    const changesForNextFrame: StepSample[] = [];
    let latest: Extract<WorkerUpdate, { type: "step" }> | undefined;
    let latestSample: StepSample | undefined;
    let loaded = false;
    let water: WaterView | undefined;
    let sky: WeatherView | undefined;
    const air = new AirView(params.get("nebel")!=="0",params.get("rauch")!=="0",params.get("staub")!=="0");
    const rain=lagoon?new RainView():undefined;
    let flowTime = 0;
    let frameNumber = 0, lastPresentedStep = 0, previousFrameAt = 0;
    let previousAnimation: number | undefined;
    let nextFrameAt = 0;
    const skipped = { throttle: 0, gpuBusy: 0, longestRafGapMs: 0 };

    async function prepareView() {
      if(rain) renderer.useRain(rain);
      if (water) renderer.useWater(water);
      if (sky) renderer.useWeather(sky);
      const probeGpuMs: number[] = [];
      if (autoQuality && renderer.adapterInfo.timestampQuery) {
        status.textContent = `Messe Grafikkartenzeit · ${site?.title} …`;
        renderer.updateTerrain(projection);
        for (let index = 0; index < 9 && !failed; index++) {
          const eye = camera.view.eye.clone().addScaledVector(camera.view.right, 0.03 * Math.max(0, index - 3));
          const frame = renderer.render({ ...camera.view, eye }, { recordGpuTime: true, exportLandMask });
          const [, gpu] = await Promise.all([frame.done, frame.gpu]);
          if (index >= 4 && gpu && Number.isFinite(gpu.frameMs) && gpu.frameMs > 0) probeGpuMs.push(gpu.frameMs);
        }
        if (failed) return;
      }
      if(autoQuality){
          quality = qualityFromProbe(probeGpuMs.length===5?Math.max(...probeGpuMs):Infinity);
          if (quality !== 2) {
            renderer.dispose();
            renderer = await makeRenderer(quality);
            if (water) renderer.useWater(water);
            if (sky) renderer.useWeather(sky);
            renderer.useAir(air);
            if(rain) renderer.useRain(rain);
            projection.invalidate();
          }
      }
      root.dataset.qualitaet = String(quality);
      if (measurement) {
        measurement.adapter = renderer.adapterInfo;
        measurement.quality = { requested: qualityParam, effective: quality,
          reason: forcedQuality ? "address" : probeGpuMs.length === 5 ? "gpu-probe" : "no-gpu-timing", probeGpuMs };
      }
      loaded = true;
    }

    function coreFailure(message: string) {
      if (!coreReady && core.threads) {
        worker?.terminate();
        if (core.reason !== "address") clearCache();
        core = { ...core, threads: 0, reason: "pool-failed", fallbackError: message };
        startWorker();
      } else {
        fail(message);
      }
    }

    const domain = terrain === "stadtblock" ? 3 : terrain === "wueste" ? 2 : site ? 1 : 0;
    if (domain && params.get("umwelt") !== "0") {
      environment = new Worker(new URL("./umwelt/umwelt.worker.ts", import.meta.url), { type: "module" });
      if (measurement) measurement.umwelt = [];
      environment.onerror = event => fail(event.message);
      environment.onmessage = ({ data }: MessageEvent<EnvironmentOutput>) => {
        if (data.type === "error") fail(data.message);
        else if (data.type === "report") {
          const { surfaces, clouds, outside, gas, films, wind, ...report } = data;
          if(rain && params.get("pflanzenwind")!=="0"){
            rain.tick=report.tick;
            if(wind)rain.wind=wind;
          }
          rain?.update(films);
          air.update(report.weather.values[3],outside,gas,report.air.balance);
          if(!report.tick) renderer.useAir(air);
          if (lagoon)
            (sky ??= new WeatherView(params.get("wolken") !== "0",siteSeed ?? 17845293,params)).update(report.weather,clouds);
          sky?.storm(report.tick,report.weather.values,params.get("blitz")==="0"?[]:report.lightning);
          measurement?.umwelt?.push(report);
          if (surfaces && site?.water && params.get("wasser") !== "0") (water ??= new WaterView()).update(surfaces);
          if (report.water.columns && report.tick && params.get("stroemung") !== "0") flowTime += 1 / 60;
          if (report.tick === 0 && lagoon) void prepareView().catch(error => fail(String(error)));
        }
      };
      environment.postMessage({ type: "init", site: domain, seed: siteSeed ?? 17845293, weather:weatherOptions(params,domain),canopy:renderer.interception() } satisfies EnvironmentInput);
    }

    function receive({ data }: MessageEvent<WorkerUpdate>) {
      const receivedAt = measurement ? clockMs() : 0;
      if (data.type === "error") {
        if (data.coreStart) coreFailure(data.message);
        else fail(data.message);
        return;
      }
      if (measurement && data.coreMemoryBytes !== undefined) measurement.coreMemoryBytes = data.coreMemoryBytes;
      if (environment) {
        const { blockKeys, blockBits, materialBlockKeys, materialBlockOffsets, materialBlockValues } = data.changes;
        const tick=data.type === "ready" ? 0 : data.report.step;
        const probe=measurement && params.get("luftprobe")==="1";
        const origin=22+128*15+4096*32;
        environment.postMessage({ type:"step", tick,
          pulse:probe && tick===240?[origin,20000,0]:probe && tick===420?[origin,0,10]:undefined,
          changes:{ blockKeys, blockBits, materialBlockKeys, materialBlockOffsets, materialBlockValues }
        } satisfies EnvironmentInput);
      }
      projection.apply(data.changes);
      if (data.changes.materialBlockKeys?.length || (!diagnostic?.omitDynamicProjection && (data.changes.bodyIds.length || data.changes.removedIds.length))) {
        bodyChanges.push(data.changes);
      }
      if (data.type === "ready") {
        coreReady = true;
        if (measurement) measurement.core = data.core;
        if (!lagoon) loaded = true;
        else if (!environment) void prepareView().catch(error => fail(String(error)));
        return;
      }
      if (!diagnostic?.omitDynamicProjection && data.changes.particleCellCounts.length) {
        const { particlePositions, particleVelocities, particleCellCounts } = data.changes;
        pendingParticles.push([{ particlePositions, particleVelocities, particleCellCounts }, data.report.step]);
      }
      latest = data;
      if (measurement) {
        const { report, startedAt, endedAt, edits } = data;
        const { blockKeys, bodyIds, removedIds, particleCellCounts } = data.changes;
        const sample = { report, startedAt, endedAt, edits, receivedAt, changes: {
          blocks: blockKeys.length / 3, createdBodies: bodyIds.length,
          removedBodies: removedIds.length, particles: particleCellCounts.length,
        } };
        latestSample = sample;
        measurement.steps.push(sample);
        measurement.timeScale.push(...data.timeScale);
        if (edits.length) editsForNextFrame.push(sample);
        if (blockKeys.length || (!diagnostic?.omitDynamicProjection &&
          (bodyIds.length || removedIds.length || particleCellCounts.length))) changesForNextFrame.push(sample);
      }
    }
    function startWorker() {
      const current = createWorker();
      worker = current;
      current.onmessage = event => {
        if (!failed && worker === current) receive(event);
      };
      current.onerror = event => {
        if (!failed && worker === current) coreFailure(event.message);
      };
      current.postMessage({ ...options, wasmUrl: core.threads ? threadedUrl : serialUrl, core });
    }
    startWorker();

    function renderFrame(now: number) {
      const rafGap = now - (previousAnimation ?? now);
      camera.move(rafGap / 1000);
      previousAnimation = now;
      if (!loaded) return;
      skipped.longestRafGapMs = Math.max(skipped.longestRafGapMs, rafGap);
      if (now + 0.5 < nextFrameAt) {
        skipped.throttle++;
        const repeat = cacheScene && renderer.repeatPresent();
        if (repeat) {
          if (repeatedPresents) {
            const sample: (typeof repeatedPresents)[number] = { submittedAt: repeat.submittedAt };
            repeatedPresents.push(sample);
            void repeat.done.then(completedAt => { sample.completedAt = completedAt; }).catch(error => fail(String(error)));
          } else {
            void repeat.done.catch(error => fail(String(error)));
          }
        }
        return;
      }
      if (!renderer.canRender()) {
        skipped.gpuBusy++;
        return;
      }
      const startedAt = clockMs();
      renderer.updateTerrain(projection);
      for (const changes of bodyChanges.splice(0)) {
        renderer.updateMaterialBlocks(changes);
        if (!diagnostic?.omitDynamicProjection) renderer.updateBodies(changes);
      }
      if (!diagnostic?.omitDynamicProjection) {
        if (latest && latest.report.step !== lastPresentedStep) renderer.updatePoses(latest.states);
        for (const [changes, step] of pendingParticles) renderer.addParticles(changes, step);
        pendingParticles.length = 0;
      }
      const frame = renderer.render(camera.view, { particleStep: latest?.report.step ?? 0, exportLandMask, waterTime: flowTime });

      nextFrameAt = nextFrameAt > 0 && now - nextFrameAt < frameInterval
        ? nextFrameAt + frameInterval
        : now + frameInterval;
      const step = latest?.report.step ?? 0;
      if (measurement) {
        const edits = editsForNextFrame.splice(0);
        const changed = changesForNextFrame.splice(0);
        const shown = new Map([...edits, ...changed].map(update => [update.report.step, update]));
        if (step !== lastPresentedStep && latestSample && !shown.has(step)) shown.set(step, latestSample);
        const sample: FrameSample = {
          frame: ++frameNumber, step, editSteps: edits.map(edit => edit.report.step), submittedAt: frame.submittedAt,
          changedSteps: changed.map(update => update.report.step), animationAt: performance.timeOrigin + now,
          renderStartedAt: startedAt, skipped: { ...skipped },
          cpuIntervalMs: previousFrameAt ? frame.submittedAt - previousFrameAt : null,
          cpuWorkMs: frame.submittedAt - startedAt,
          shown: [...shown.values()].map(update => {
            const toSubmitMs = frame.submittedAt - update.endedAt;
            let framesToSubmit = 1;
            for (let index = measurement.frames.length - 1; index >= 0 &&
              measurement.frames[index].submittedAt > update.endedAt; index--) framesToSubmit++;
            return { step: update.report.step, toSubmitMs, framesToSubmit,
              targetSlotsToSubmit: frameInterval ? Math.ceil(toSubmitMs / frameInterval) : undefined };
          }),
        };
        previousFrameAt = frame.submittedAt;
        measurement.frames.push(sample);
        void frame.done.then(completedAt => {
          sample.completedAt = completedAt;
          sample.shown.forEach(timing => timing.toDoneMs = completedAt - shown.get(timing.step)!.endedAt);
        }).catch(error => fail(String(error)));
        void frame.gpu?.then(gpu => {
          sample.gpu = gpu;
          sample.gpuReadAt = clockMs();
        }).catch(error => fail(String(error)));
      } else {
        void frame.done.catch(error => fail(String(error)));
      }
      skipped.throttle = skipped.gpuBusy = skipped.longestRafGapMs = 0;
      lastPresentedStep = step;
      if (root.dataset.state !== "ready") {
        void frame.done.then(() => {
          if (!failed) {
            root.dataset.state = "ready";
            status.textContent = lagoon ? `Stufe ${quality} · ${lagoonQualityProfiles[quality].name}` : "";
          }
        }).catch(error => fail(String(error)));
      }
    }
    function animate(now: number) {
      if (failed) return;
      if (diagnostic?.timerThrottle && frameInterval && !cacheScene) {
        renderFrame(now);
        // Leave half a 60 Hz display interval for the requested RAF.
        setTimeout(() => requestAnimationFrame(animate), Math.max(0, nextFrameAt - performance.now() - 8));
      } else {
        requestAnimationFrame(animate);
        renderFrame(now);
      }
    }
    requestAnimationFrame(animate);
  } catch (error) {
    fail(error instanceof Error ? error.message : String(error));
  }
}
