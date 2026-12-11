// One texel per XZ column. Only the displayed surface is rounded to the closest voxel.
export class WaterView {
  readonly masks = new Uint32Array(512 * 512 * 4);
  private readonly tops = new Uint32Array(129);
  private left = 512;
  private right = -1;
  private near = 512;
  private far = -1;
  maxY = 0;

  private height(offset: number) {
    for (let k = 3; k >= 0; k--) {
      const bits = this.masks[offset + k];
      if (bits) return 32 * (k + 1) - Math.clz32(bits);
    }
    return 0;
  }

  update(words: Uint32Array) {
    for (let i = 0; i < words.length; i += 5) {
      const index = words[i], offset = index * 4;
      const previous = this.height(offset);
      if (previous) this.tops[previous]--;
      for (let k = 0; k < 4; k++) this.masks[offset + k] = words[i + 1 + k];
      const next = this.height(offset);
      if (next) this.tops[next]++;
      const x = index % 512, z = index >>> 9;
      this.left = Math.min(this.left, x);
      this.right = Math.max(this.right, x);
      this.near = Math.min(this.near, z);
      this.far = Math.max(this.far, z);
    }
    let top = 128;
    while (top > 0 && !this.tops[top]) top--;
    this.maxY = top / 8;
  }

  upload(device: GPUDevice, texture: GPUTexture, full: boolean) {
    if (full) {
      this.left = this.near = 0;
      this.right = this.far = 511;
    }
    if (this.right < this.left) return;
    device.queue.writeTexture({ texture, origin: [this.left, this.near] }, this.masks,
      { offset: 16 * (this.left + this.near * 512), bytesPerRow: 512 * 16 },
      [this.right - this.left + 1, this.far - this.near + 1]);
    this.left = this.near = 512;
    this.right = this.far = -1;
  }
}
