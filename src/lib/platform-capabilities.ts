import { invoke, isTauri } from "@tauri-apps/api/core";

export interface PlatformCapabilities {
  platform: string;
  supports_dock_icon: boolean;
  supports_menu_bar_level: boolean;
  supports_permission_drag_shelf: boolean;
  supports_updater: boolean;
  supports_per_app_system_audio: boolean;
}

export let capabilities: PlatformCapabilities | undefined;

export async function loadPlatformCapabilities() {
  if (isTauri()) {
    capabilities = await invoke<PlatformCapabilities>("get_platform_capabilities");
  }
}

export function fileLabels() {
  return capabilities?.platform === "windows"
    ? { manager: "Explorer", trash: "Recycle Bin", systemTrash: "Recycle Bin" }
    : { manager: "Finder", trash: "Trash", systemTrash: "macOS Trash" };
}

export function deviceName() {
  return capabilities?.platform === "windows" ? "PC" : "Mac";
}
