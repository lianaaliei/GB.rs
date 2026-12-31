/* tslint:disable */
/* eslint-disable */

export class Gb {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Runs one video frame and returns the RGBA framebuffer (160x144).
     */
    frame(): Uint8Array;
    /**
     * bit: 0 right, 1 left, 2 up, 3 down, 4 A, 5 B, 6 select, 7 start
     */
    key(bit: number, down: boolean): void;
    constructor(rom: Uint8Array | number[]);
    /**
     * Text sent over the serial port (Blargg test ROMs print here).
     */
    serial(): string;
    title(): string;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_gb_free: (a: number, b: number) => void;
    readonly gb_frame: (a: number) => [number, number];
    readonly gb_key: (a: number, b: number, c: number) => void;
    readonly gb_new: (a: number, b: number) => number;
    readonly gb_serial: (a: number) => [number, number];
    readonly gb_title: (a: number) => [number, number];
    readonly __wbindgen_externrefs: WebAssembly.Table;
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
