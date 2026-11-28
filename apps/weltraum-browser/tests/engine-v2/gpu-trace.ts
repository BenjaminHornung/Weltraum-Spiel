import type { Page } from "@playwright/test";

export async function installGpuTrace(page: Page, disableTimestamps: boolean, pool = false) {
  await page.addInitScript(({ disableTimestamps, pool }) => {
    const events: { operation: string; startAt: number; endAt: number; bytes?: number; inFlight?: number }[] = [];
    Object.assign(window, { __engineV2GpuTrace: events });
    const clock = () => performance.timeOrigin + performance.now();
    let submitted = 0, completed = 0;
    const pools = new WeakMap<GPUDevice, Map<number, GPUBuffer[]>>();
    const owners = new WeakMap<GPUBuffer, GPUDevice>();
    const pending = new WeakSet<GPUBuffer>();
    const rawCreate = GPUDevice.prototype.createBuffer;
    const rawDestroy = GPUBuffer.prototype.destroy;
    const rawDone = GPUQueue.prototype.onSubmittedWorkDone;

    function wrap(prototype: object, operation: string, getBytes?: (args: unknown[]) => number | undefined) {
      const descriptor = Object.getOwnPropertyDescriptor(prototype, operation)!;
      const original = descriptor.value as (...args: unknown[]) => unknown;
      Object.defineProperty(prototype, operation, { ...descriptor, value: function(this: unknown, ...args: unknown[]) {
        const startAt = clock();
        const bytes = getBytes?.(args);
        const save = () => events.push({ operation, startAt, endAt: clock(), bytes });
        const result = original.apply(this, args);
        if (operation === "submit") submitted++;
        if (result instanceof Promise) void result.then(save, save);
        else save();
        return result;
      } });
    }

    wrap(GPUDevice.prototype, "createRenderPipelineAsync");
    wrap(GPUDevice.prototype, "createTexture");
    wrap(GPUDevice.prototype, "createBindGroup");
    wrap(GPUQueue.prototype, "writeBuffer", ([, , data]) => data instanceof ArrayBuffer || ArrayBuffer.isView(data) ? data.byteLength : undefined);
    wrap(GPUQueue.prototype, "submit");
    wrap(GPUBuffer.prototype, "mapAsync");

    GPUQueue.prototype.onSubmittedWorkDone = function() {
      const fence = submitted;
      const result = rawDone.call(this);
      void result.then(() => { completed = Math.max(completed, fence); }, () => {});
      return result;
    };
    GPUDevice.prototype.createBuffer = function(descriptor) {
      const startAt = clock();
      const reusable = (descriptor.usage & GPUBufferUsage.VERTEX) !== 0 && !descriptor.mappedAtCreation;
      const grows = pool && (reusable || (descriptor.usage & GPUBufferUsage.STORAGE) !== 0);
      const size = grows ? 2 ** Math.ceil(Math.log2(Math.max(4, descriptor.size))) : descriptor.size;
      const reused = pool && reusable ? pools.get(this)?.get(size)?.pop() : undefined;
      const buffer = reused ?? rawCreate.call(this, { ...descriptor, size });
      owners.set(buffer, this);
      events.push({ operation: reused ? "reuseBuffer" : "createBuffer", startAt, endAt: clock(), bytes: size,
        inFlight: submitted - completed });
      return buffer;
    };
    GPUBuffer.prototype.destroy = function() {
      const buffer = this;
      const device = owners.get(buffer);
      const startAt = clock();
      events.push({ operation: "destroyRequested", startAt, endAt: startAt, bytes: buffer.size,
        inFlight: submitted - completed });
      if (pool && device && !pending.has(buffer)) {
        pending.add(buffer);
        const finish = () => {
          pending.delete(buffer);
          const vertex = (buffer.usage & GPUBufferUsage.VERTEX) !== 0;
          if (vertex) {
            const bySize = pools.get(device) ?? new Map<number, GPUBuffer[]>();
            const buffers = bySize.get(buffer.size) ?? [];
            if (buffers.length < 32) {
              buffers.push(buffer);
              bySize.set(buffer.size, buffers);
              pools.set(device, bySize);
              events.push({ operation: "recycleBuffer", startAt, endAt: clock(), bytes: buffer.size });
              return;
            }
          }
          rawDestroy.call(buffer);
          events.push({ operation: "destroyAfterFence", startAt, endAt: clock(), bytes: buffer.size });
        };
        void rawDone.call(device.queue).then(finish, () => rawDestroy.call(buffer));
      } else if (!pending.has(buffer)) {
        rawDestroy.call(buffer);
      }
    };

    if (disableTimestamps) {
      const requestAdapter = GPU.prototype.requestAdapter;
      GPU.prototype.requestAdapter = async function(options) {
        const adapter = await requestAdapter.call(this, options);
        if (adapter) {
          const features = adapter.features;
          const has = features.has.bind(features);
          Object.defineProperty(features, "has", { value: (feature: GPUFeatureName) =>
            feature !== "timestamp-query" && has(feature) });
        }
        return adapter;
      };
    }
  }, { disableTimestamps, pool });
}

export async function readGpuTrace(page: Page) {
  return page.evaluate(() => (window as Window & { __engineV2GpuTrace?: unknown }).__engineV2GpuTrace);
}
