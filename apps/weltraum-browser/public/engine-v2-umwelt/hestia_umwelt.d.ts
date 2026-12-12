/* tslint:disable */
/* eslint-disable */

/**
 * A single 64 m domain. The only clock is the completed core tick.
 */
export class Environment {
    free(): void;
    [Symbol.dispose](): void;
    aerosol(index: number, smoke: number, radius: number): void;
    aerosol_balance(): BigUint64Array;
    aerosol_changes(): Uint32Array;
    aerosol_pending(): number;
    age(): number;
    air_age(): number;
    air_pending(): number;
    air_work(): number;
    canopy(cells: Uint32Array | number[]): void;
    checksum(): bigint;
    clouds(): Int32Array;
    configure_weather(start_seconds: number, speed: number, profile: number): void;
    films(): Uint32Array;
    lightning(): Uint32Array;
    load(bytes: Uint8Array | number[]): void;
    constructor(site: number, seed: number);
    occupied(): number;
    open_air(): Uint8Array;
    pending(): number;
    plant_wind(): Int16Array;
    precipitation(): BigUint64Array;
    pulse_age(): number;
    runoff(): bigint;
    save(): Uint8Array;
    step(tick: number, keys: Int32Array | number[], bits: Uint8Array | number[], materials: Int32Array | number[], offsets: Uint32Array | number[], values: Uint8Array | number[]): void;
    surfaces(full: boolean): Uint32Array;
    tick(): number | undefined;
    water_active_ticks(): number;
    water_boundary(): bigint;
    water_pending(): number;
    water_volume(): bigint;
    water_work(): number;
    weather(): Int32Array;
    weather_command(values: BigInt64Array | bigint[]): void;
    weather_tick(): bigint;
    wind(x: number, y: number, z: number): Int32Array;
    work(): number;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_environment_free: (a: number, b: number) => void;
    readonly environment_aerosol: (a: number, b: number, c: number, d: number) => [number, number];
    readonly environment_aerosol_balance: (a: number) => [number, number];
    readonly environment_aerosol_changes: (a: number) => [number, number];
    readonly environment_aerosol_pending: (a: number) => number;
    readonly environment_age: (a: number) => number;
    readonly environment_air_age: (a: number) => number;
    readonly environment_air_pending: (a: number) => number;
    readonly environment_air_work: (a: number) => number;
    readonly environment_canopy: (a: number, b: number, c: number) => [number, number];
    readonly environment_checksum: (a: number) => [bigint, number, number];
    readonly environment_clouds: (a: number) => [number, number];
    readonly environment_configure_weather: (a: number, b: number, c: number, d: number) => [number, number];
    readonly environment_films: (a: number) => [number, number];
    readonly environment_lightning: (a: number) => [number, number];
    readonly environment_load: (a: number, b: number, c: number) => [number, number];
    readonly environment_new: (a: number, b: number) => number;
    readonly environment_occupied: (a: number) => number;
    readonly environment_open_air: (a: number) => [number, number];
    readonly environment_pending: (a: number) => number;
    readonly environment_plant_wind: (a: number) => [number, number];
    readonly environment_precipitation: (a: number) => [number, number];
    readonly environment_pulse_age: (a: number) => number;
    readonly environment_runoff: (a: number) => bigint;
    readonly environment_save: (a: number) => [number, number, number, number];
    readonly environment_step: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number, l: number) => [number, number];
    readonly environment_surfaces: (a: number, b: number) => [number, number];
    readonly environment_tick: (a: number) => number;
    readonly environment_water_active_ticks: (a: number) => number;
    readonly environment_water_boundary: (a: number) => bigint;
    readonly environment_water_pending: (a: number) => number;
    readonly environment_water_volume: (a: number) => bigint;
    readonly environment_water_work: (a: number) => number;
    readonly environment_weather: (a: number) => [number, number];
    readonly environment_weather_command: (a: number, b: number, c: number) => [number, number];
    readonly environment_weather_tick: (a: number) => bigint;
    readonly environment_wind: (a: number, b: number, c: number, d: number) => [number, number];
    readonly environment_work: (a: number) => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
