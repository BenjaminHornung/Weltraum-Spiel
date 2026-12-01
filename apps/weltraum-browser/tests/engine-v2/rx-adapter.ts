import { expect } from "@playwright/test";

export function expectRx7900Xtx(adapter: NonNullable<Window["__engineV2"]>["adapter"]) {
  expect(adapter?.isFallbackAdapter).toBe(false);
  expect(adapter?.vendor).toMatch(/^(amd|0x1002)$/i);
  expect(adapter?.device.toLowerCase()).toBe("0x744c");
  expect(adapter?.description).toMatch(/Radeon RX 7900 XTX/i);
}
