// @vitest-environment jsdom
import { renderToStaticMarkup as markup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { loadPlatformCapabilities } from "@/lib/platform-capabilities";
import { mockSnapshot } from "@/lib/app-state";
import { ModelManager } from "./ModelManager";
import { TranscriptionCostsView } from "./TranscriptionCostsPage";
import { TranscriptsView } from "./TranscriptsView";
import { AdvancedSettings } from "./settings/AdvancedSettings";
import { AudioSettings } from "./settings/AudioSettings";
import { DictationSettings } from "./settings/DictationSettings";
import { RecentDictations } from "./settings/RecentDictations";
import { LiveWebhookSettings } from "./settings/LiveWebhookSettings";
import type { SettingsActions } from "./settings/types";

vi.mock("@tauri-apps/api/core", async (original) => ({
  ...await original<typeof import("@tauri-apps/api/core")>(),
  isTauri: () => true,
  invoke: vi.fn(),
}));

describe.each(["windows", "macos"])("%s wording", (platform) => {
  const mac = platform === "macos";
  const snapshot = mockSnapshot();
  const actions = {} as SettingsActions;
  beforeEach(async () => {
    vi.mocked(invoke).mockResolvedValueOnce({ platform });
    await loadPlatformCapabilities();
  });

  it("requires Accessibility permission for auto-type only on Mac", () => {
    const html = markup(
      <AdvancedSettings settings={snapshot.settings} onPatch={vi.fn()} />,
    );
    const requirement = mac
      ? "Requires running input, transcription, and Accessibility permission."
      : "Requires running input and transcription.";
    expect(html).toContain(
      "Uses Primary or merged microphones, never app audio or imported files. " + requirement,
    );
    if (!mac) expect(html).not.toContain("Accessibility permission");
  });

  it("locates Cancel Current Operation", () => {
    const html = markup(<DictationSettings snapshot={snapshot} actions={actions} />);
    expect(html).toContain("Cancel Current Operation from the " + (mac ? "menu bar" : "system tray"));
    expect(html).not.toContain(mac ? "system tray" : "menu bar");
  });

  it("names the device in recent dictations, models, costs and webhooks", () => {
    const { settings, models } = snapshot;
    const views = [
      <RecentDictations snapshot={snapshot} />,
      <ModelManager models={models} settings={settings} onPatch={vi.fn()} onVerify={vi.fn()}
        onDownload={vi.fn()} onCancelDownload={vi.fn()} onDelete={vi.fn()} />,
      <TranscriptionCostsView details={null} loading error={null} onRefresh={vi.fn()} onBack={vi.fn()} />,
      <LiveWebhookSettings settings={settings.live_transcription_webhook} onSave={vi.fn()} />,
    ];
    for (const view of views) {
      const html = markup(view);
      expect(html).toContain(mac ? "this Mac" : "this PC");
      expect(html).not.toMatch(mac ? /this PC/i : /this Mac/i);
    }
  });

  it("shows iCloud gaps only on Mac for empty and partially loaded days", () => {
    const day = "2026-05-14";
    const entry = { transcript_path: "/a.txt", audio_path: "/a.wav", text: "Hello",
      recorded_at: day + "T12:00:00" };
    for (const partial of [false, true]) {
      const html = markup(<TranscriptsView today={new Date(entry.recorded_at)}
        days={[{ day, count: 3 }]} entriesByDay={partial ? new Map([[day, [entry]]]) : new Map()} />);
      expect(html.includes(partial ? "2 more in iCloud" : "3 in iCloud — press Reload")).toBe(mac);
      if (!mac) expect(html).not.toContain("iCloud");
    }
  });

  it("offers Screen Recording Permission only on Mac", () => {
    const html = markup(<AudioSettings snapshot={snapshot} actions={actions} />);
    expect(html.includes("Screen Recording Permission")).toBe(mac);
  });
});
