// @vitest-environment jsdom

import { render } from "@testing-library/react";
import { StrictMode } from "react";
import { expect, it, vi } from "vitest";
import { TranscriptPlayerDock } from "./TranscriptPlayerDock";

it("releases the playing transcript file when switching to Activity", () => {
  const play = vi.spyOn(HTMLMediaElement.prototype, "play").mockResolvedValue();
  const view = render(
    <StrictMode>
      <TranscriptPlayerDock
        entry={{
          audio_path: "/recordings/120000.m4a",
          transcript_path: "/recordings/120000.txt",
          recorded_at: "2026-07-15T12:00:00+09:00",
          text: "Recording",
        }}
        paused={false}
        autoPlayNext={false}
        onClose={() => {}}
        onPausedChange={() => {}}
        onEnded={() => {}}
      />
    </StrictMode>,
  );
  expect(play).toHaveBeenCalled();
  play.mockRestore();
  const audio = view.container.querySelector("audio")!;
  expect(audio.getAttribute("src")).toContain("120000.m4a");
  const pause = vi.spyOn(audio, "pause").mockImplementation(() => {});
  const load = vi.spyOn(audio, "load").mockImplementation(() => {});
  view.rerender(<div>Activity</div>);
  expect(pause).toHaveBeenCalledBefore(load);
  expect(audio.hasAttribute("src")).toBe(false);
});
