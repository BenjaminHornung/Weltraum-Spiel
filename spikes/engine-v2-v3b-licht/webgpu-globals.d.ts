// The installed TypeScript DOM library supplies WebGPU interfaces but omits these flag objects.
declare const GPUBufferUsage: Readonly<Record<"VERTEX" | "STORAGE" | "UNIFORM" | "COPY_DST" | "COPY_SRC" | "QUERY_RESOLVE" | "MAP_READ", number>>;
declare const GPUTextureUsage: Readonly<Record<"RENDER_ATTACHMENT" | "COPY_SRC" | "TEXTURE_BINDING", number>>;
declare const GPUShaderStage: Readonly<Record<"VERTEX" | "FRAGMENT" | "COMPUTE", number>>;
declare const GPUMapMode: Readonly<Record<"READ", number>>;
