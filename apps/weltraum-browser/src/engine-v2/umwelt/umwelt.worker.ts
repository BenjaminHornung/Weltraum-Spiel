import type { Changes } from "../protocol";
import type { WeatherReport, weatherOptions } from "./weatherView";
import type * as Module from "../../../public/engine-v2-umwelt/hestia_umwelt.js";

export type TerrainDelta = Pick<Changes, "blockKeys" | "blockBits" | "materialBlockKeys" |
  "materialBlockOffsets" | "materialBlockValues">;
export type EnvironmentInput =
  | { type: "init"; site: number; seed: number; snapshot?: Uint8Array; weather:ReturnType<typeof weatherOptions>; canopy?: Uint32Array }
  | { type: "step"; tick: number; changes: TerrainDelta; pulse?:[number,number,number] }
  | { type: "save" };

export type EnvironmentReport = {
  type: "report"; tick: number; work: number; pending: number; age: number;
  occupied: number; checksum?: string; elapsedMs: number; auditMs: number;
  weather:WeatherReport;
  precipitation:string[]; runoff:number; lightning:number[];
  air:{work:number;pending:number;age:number;wind:number[];balance:number[];aerosolPending:number;pulseAge:number};
  water: { volume: number; boundary: number; work: number; pending: number; activeTicks: number; columns: number };
};
export type EnvironmentOutput = (EnvironmentReport & { surfaces?: Uint32Array; clouds?: Int32Array; outside?:Uint8Array; gas?:Uint32Array; films?:Uint32Array; wind?:Int16Array }) | { type: "error"; message: string }
  | { type: "snapshot"; tick: number; bytes: Uint8Array };

const worker = self as unknown as {
  onmessage: (event: MessageEvent<EnvironmentInput>) => void;
  postMessage: (output: EnvironmentOutput, transfer?: Transferable[]) => void;
};
const emptyKeys = new Int32Array();
const emptyOffsets = new Uint32Array();
const emptyValues = new Uint8Array();
let world: Module.Environment | undefined;
let failed = false;

async function receive(data: EnvironmentInput) {
  if (failed) return;
  if (data.type === "init") {
    if (world) throw Error("Umwelt bereits gestartet");
    const path = new URL("/engine-v2-umwelt/hestia_umwelt.js", location.origin).href;
    const module: typeof Module = await import(/* @vite-ignore */ path);
    await module.default();
    world = new module.Environment(data.site, data.seed);
    if (data.snapshot) world.load(data.snapshot);
    else {
      const {start,speed,profile,command}=data.weather;
      world.configure_weather(start,speed,profile);
      if(data.canopy) world.canopy(data.canopy);
      if(command) world.weather_command(BigInt64Array.from(command,BigInt));
    }
    return;
  }
  if (!world) throw Error("Umwelt ohne Startzustand");
  if (data.type === "save") {
    const bytes = world.save();
    worker.postMessage({ type: "snapshot", tick: world.tick()!, bytes }, [bytes.buffer]);
    return;
  }
  const { tick, changes } = data;
  const start = performance.now();
  if(data.pulse)world.aerosol(...data.pulse);
  world.step(tick, changes.blockKeys, changes.blockBits, changes.materialBlockKeys ?? emptyKeys,
    changes.materialBlockOffsets ?? emptyOffsets, changes.materialBlockValues ?? emptyValues);
  const surfaces = world.surfaces(tick === 0);
  const weather={time:Number(world.weather_tick()),values:Array.from(world.weather())};
  const clouds=world.clouds();
  const outside=world.open_air();
  const gas=world.aerosol_changes();
  const wind=tick%12===0?world.plant_wind():new Int16Array();
  const films=world.films();
  const ledger=world.precipitation();
  const precipitation=Array.from({length:ledger.length/2},(_,i)=>(ledger[2*i]+(ledger[2*i+1]<<64n)).toString());
  const runoff=Number(world.runoff());
  const [input,waiting,film,snow,dry,out,,fraction]=precipitation.map(BigInt);
  if((input-waiting-film-snow-dry-out)*16711680n!==BigInt(runoff)*62500000n*4320000n+fraction)
    throw Error("Niederschlagsbilanz in Schritt "+tick);
  const lightning=Array.from(world.lightning());
  const balance=Array.from(world.aerosol_balance(),Number);
  for(let k=0;k<3;k++)if(balance[k]+balance[k+6]+balance[k+9]!==balance[k+3])throw Error("Luftbilanz in Schritt "+tick);
  const air={work:world.air_work(),pending:world.air_pending(),age:world.air_age(),wind:Array.from(world.wind(34,4,18)),
    balance,aerosolPending:world.aerosol_pending(),pulseAge:world.pulse_age()};
  // 512² × 128 × 16,711,680 fits exactly in a JavaScript safe integer.
  const water = { volume: Number(world.water_volume()), boundary: Number(world.water_boundary()),
    work: world.water_work(), pending: world.water_pending(), activeTicks: world.water_active_ticks(), columns: surfaces.length / 5 };
  if (!Number.isSafeInteger(water.volume) || !Number.isSafeInteger(water.boundary)) throw Error("Wasserkonto zu groß");
  const end = performance.now();
  const checksum = tick % 600 === 0 ? world.checksum().toString(16).padStart(16,"0") : undefined;
  worker.postMessage({ type:"report", tick, work:world.work(), pending:world.pending(), age:world.age(),
    occupied:world.occupied(), water, weather, air, outside:outside.length?outside:undefined,gas:gas.length?gas:undefined,
    precipitation,runoff,lightning,films:films.length?films:undefined,wind:wind.length?wind:undefined,
    clouds: clouds.length ? clouds : undefined, surfaces: surfaces.length ? surfaces : undefined,
    checksum, elapsedMs:end-start, auditMs:performance.now()-end },
    [surfaces,clouds,outside,gas,films,wind].filter(data=>data.length).map(data=>data.buffer));
}

// Preserve the order of arrivals during asynchronous WASM compilation as well.
let previous = Promise.resolve();
worker.onmessage = ({ data }) => {
  previous = previous.then(() => receive(data)).catch(error => {
    failed = true;
    worker.postMessage({type:"error", message:String(error)});
  });
};
