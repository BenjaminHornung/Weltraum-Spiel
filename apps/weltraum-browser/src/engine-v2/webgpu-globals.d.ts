// The TypeScript DOM library supplies the WebGPU interfaces, but omits these flag objects.
declare const GPUBufferUsage: Readonly<Record<"VERTEX" | "STORAGE" | "UNIFORM" | "COPY_DST" | "COPY_SRC" | "QUERY_RESOLVE" | "MAP_READ", number>>;
declare const GPUTextureUsage: Readonly<Record<"RENDER_ATTACHMENT" | "TEXTURE_BINDING" | "STORAGE_BINDING" | "COPY_SRC" | "COPY_DST", number>>;
declare const GPUShaderStage: Readonly<Record<"VERTEX" | "FRAGMENT" | "COMPUTE", number>>;
declare const GPUMapMode: Readonly<Record<"READ", number>>;

interface HTMLCanvasElement {
  getContext(contextId: "webgpu"): GPUCanvasContext | null;
}
