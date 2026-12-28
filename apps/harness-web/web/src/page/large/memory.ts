import { hasEntered, passFocusTo } from "../focus";
import type { Position } from "../messages";

export type Memory = {
  keep: (place: Position) => void;
  restore: (frame: HTMLIFrameElement | null) => boolean;
  left: (frame: HTMLIFrameElement | null) => void;
  shown: (frame: HTMLIFrameElement | null) => void;
};

export function newMemory(): Memory {
  let place: Position | null = null;
  let hadFocus = false;

  return {
    keep: (now) => {
      place = now;
    },
    restore: (frame) => {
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
