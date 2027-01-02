import { hasEntered, passFocusTo } from "../focus";
import type { Position } from "../messages";

export type Memory = {
  keep: (place: Position) => void;
  restore: (frame: HTMLIFrameElement | null) => boolean;
  left: (frame: HTMLIFrameElement | null) => void;
  shown: (frame: HTMLIFrameElement | null) => void;
};

export type Kept = { place: Position | null };

export function newMemory(kept: Kept = { place: null }): Memory {
  let hadFocus = false;

  return {
    keep: (now) => {
      kept.place = now;
    },
    restore: (frame) => {
      const { place } = kept;

      if (place) {
        frame?.contentWindow?.postMessage({ harness: { place } }, "*");
      }

      return place !== null;
    },
    left: (frame) => {
      hadFocus = frame !== null && hasEntered(frame);
    },
    shown: (frame) => {
      if (hadFocus && frame) {
        hadFocus = false;
        passFocusTo(frame);
      }
    },
  };
}
