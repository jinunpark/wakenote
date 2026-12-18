import { afterEach, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { loadPlatformCapabilities } from "./platform-capabilities";
import { supportsAppUpdates } from "./app-update";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(), isTauri: () => true }));
afterEach(() => vi.unstubAllGlobals());

it.each([
  ["windows", false],
  ["macos", true],
] as const)("honors %s updater capability", async (platform, enabled) => {
  vi.stubGlobal("window", {});
  vi.mocked(invoke).mockResolvedValueOnce({ platform, supports_updater: enabled });
  await loadPlatformCapabilities();
  expect(supportsAppUpdates()).toBe(enabled);
});
