import { useEffect, useRef } from "react";
import { releaseAudio } from "@/lib/audio-playback";

export function useRecordingAudio(source: string) {
  const ref = useRef<HTMLAudioElement | null>(null);
  useEffect(() => {
    // Capture the keyed element before React clears the ref on route changes.
    const audio = ref.current;
    return () => {
      // Strict Mode also runs cleanup while the player is still mounted.
      if (audio && !audio.isConnected && audio.hasAttribute("src")) {
        releaseAudio(audio);
      }
    };
  }, [source]);
  return ref;
}
