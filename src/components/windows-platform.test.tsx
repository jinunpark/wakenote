// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { loadPlatformCapabilities } from "@/lib/platform-capabilities";
import { mockSnapshot } from "@/lib/app-state";
import { formatDictationShortcut } from "@/lib/dictation-shortcut";
import { fileUrlFromPath } from "@/lib/transcript-history";
import { QueuePanel } from "./QueuePanel";
import { TranscriptsView } from "./TranscriptsView";
import { AudioSettings } from "./settings/AudioSettings";
import { GeneralSettings } from "./settings/GeneralSettings";
import type { SettingsActions } from "./settings/types";

vi.mock("@tauri-apps/api/core", async (original) => ({
  ...await original<typeof import("@tauri-apps/api/core")>(),
  isTauri: () => true,
  invoke: vi.fn(),
}));

it("encodes Windows drive and network file links", () => {
  expect(fileUrlFromPath(String.raw`C:\Users\박\Documents\WakeNote\회의 #1.m4a`))
    .toBe("file:///C:/Users/%EB%B0%95/Documents/WakeNote/%ED%9A%8C%EC%9D%98%20%231.m4a");
  expect(fileUrlFromPath(String.raw`\\server\share\a b.m4a`))
    .toBe("file://server/share/a%20b.m4a");
});

it.each(["windows", "macos"])("renders %s actions and permission shelf launchers", async (platform) => {
  const mac = platform === "macos";
  vi.mocked(invoke).mockResolvedValueOnce({
    platform, supports_dock_icon: mac, supports_menu_bar_level: mac,
    supports_permission_drag_shelf: mac,
  });
  await loadPlatformCapabilities();
  const snapshot = mockSnapshot();
  for (const permission of Object.values(snapshot.permissions)) {
    Object.assign(permission, { status: "denied", can_open_settings: true, can_request: false });
  }
  const settings = renderToStaticMarkup(<>
    <GeneralSettings settings={snapshot.settings} onPatch={vi.fn()} />
    <AudioSettings snapshot={snapshot} actions={{} as SettingsActions} />
  </>);
  for (const label of ["Show Dock icon", "Show input level in menu bar", "Show dB unit",
    "Color the level instead of the status dot", "Accessibility Permission", "Screen Recording Permission"]) {
    expect(settings.includes(label), label).toBe(mac);
  }
  expect(settings.split(mac ? "Open System Settings" : "Open Windows Settings").length - 1).toBe(mac ? 3 : 1);
  expect(formatDictationShortcut("alt+cmd+k")).toBe(mac ? "Option + Command + K" : "Alt + Win + K");
  const queue = {
    jobs: [{ id: 1, audio_path: "/test.wav", model_id: "test", status: "failed" as const }],
    pending_count: 0, running_count: 0, failed_count: 1,
  };
  const activity = renderToStaticMarkup(
    <QueuePanel
      nowMs={Date.parse("2026-08-04T12:00:00.000Z")}
      queue={queue}
      models={[]}
      canProcessTranscription
      onImportAudioFiles={() => {}}
      onEnqueueBacklog={() => {}}
      onMarkAllRead={() => {}}
      onCancelCurrent={() => {}}
      onProcessNext={() => {}}
      onRetry={() => {}}
      onSkip={() => {}}
      selectedModelId="whisper-medium"
      onReprocess={async () => true}
    />,
  );
  const day = "2026-05-10";
  const entry = {
    transcript_path: "/tmp/a.txt",
    audio_path: "/tmp/a.wav",
    recorded_at: "2026-05-10T01:02:03+09:00",
    text: "Hello",
  };
  const { container } = render(
    <TranscriptsView
      today={new Date("2026-05-10T12:00:00+09:00")}
      days={[{ day, count: 1 }]}
      entriesByDay={new Map([[day, [entry]]])}
      onTrashTranscripts={vi.fn()}
      onExportAllDays={vi.fn()}
      onExportDay={vi.fn()}
      onOpenExportFolder={vi.fn()}
      exportState={{ status: "success", result: {
        destination_path: "/tmp/export", day_count: 1, transcript_count: 1,
      } }}
    />,
  );
  fireEvent.click(screen.getByRole("checkbox", { name: /Select transcript / }));
  const transcripts = container.innerHTML;
  cleanup();
  expect(activity).toContain(mac ? "Show in Finder" : "Show in Explorer");
  expect(transcripts).toContain(mac ? "Show export in Finder" : "Show export in Explorer");
  for (const view of [activity, transcripts]) {
    expect(view).toContain(mac ? "to Trash" : "to Recycle Bin");
  }
});

it.each(["windows", "macos"])("shows supported ASR setup on %s", async (platform) => {
  vi.mocked(invoke).mockResolvedValueOnce({ platform });
  await loadPlatformCapabilities();
  const { Onboarding } = await import("./Onboarding");
  const { ModelManager } = await import("./ModelManager");
  const snapshot = mockSnapshot();
  const renderSetup = () => renderToStaticMarkup(<>
    <Onboarding {...snapshot} />
    <ModelManager {...snapshot} onPatch={vi.fn()} onVerify={vi.fn()} onDownload={vi.fn()}
      onCancelDownload={vi.fn()} onDelete={vi.fn()} />
  </>);
  const setup = renderSetup();
  expect(setup.includes("Set up Qwen3-ASR")).toBe(platform === "macos");
  expect(setup).toContain("OpenRouter · Qwen3 ASR Flash");
  expect(setup).toContain("Whisper Medium");
  if (platform === "windows") {
    expect(setup).toContain("Selected");
    expect(setup).toContain("Download Whisper Medium in Settings → Models");
    snapshot.models.find((model) => model.id === "whisper-medium")!.status = "ready";
    expect(renderSetup()).not.toContain("Download Whisper Medium");
  }
});
