import { useEffect, useEffectEvent, type RefObject } from "react";

import { intend } from "../link/store";
import { act } from "../shell/keys";
import { hasEntered, pressedIn, release } from "./focus";
import { takeAction } from "./gate";
import { nameOf } from "./keys";
import { hearPage, type PressedKey, type Said } from "./messages";
import { cleaned, offer } from "./offered";

type Acted = Extract<Said, { kind: "offer" | "link" | "key" | "pressed" }>;

export type Shown = Exclude<Said, Acted>;

type Handlers = {
  onSaid: (said: Shown) => void;
  onLeave: () => void;
  onTaken?: (() => void) | undefined;
};

const OPENS = ["http:", "https:", "mailto:"];

function take(frame: HTMLIFrameElement, text: string, onTaken?: () => void): void {
  const plain = cleaned(text);

  if (plain.trim() !== "" && takeAction(frame)) {
    release(frame);
    onTaken?.();
    offer(plain);
  }
}

function open(frame: HTMLIFrameElement, address: string): void {
  const url = URL.parse(address);

  if (url && OPENS.includes(url.protocol) && takeAction(frame)) {
    release(frame);
    intend({ kind: "openLink", url: url.href });
  }
}

function press(frame: HTMLIFrameElement, key: PressedKey, onLeave: () => void): void {
  const name = nameOf(key);

  if (name === "leave") {
    if (hasEntered(frame)) {
      release(frame);
      onLeave();
    }
  } else if (name && takeAction(frame)) {
    act(name);
  }
}

export function useSaid(
  frame: RefObject<HTMLIFrameElement | null>,
  { onSaid, onLeave, onTaken }: Handlers,
): void {
  const hear = useEffectEvent((from: HTMLIFrameElement, said: Said): void => {
    switch (said.kind) {
      case "offer":
        return take(from, said.text, onTaken);
      case "link":
        return open(from, said.url);
      case "key":
        return press(from, said, onLeave);
      case "pressed":
        return pressedIn(from);
      case "zoomed":
        return takeAction(from) ? onSaid(said) : undefined;
      default:
        return onSaid(said);
    }
  });

  useEffect(() => {
    const { current } = frame;
    const page = current?.contentWindow;

    return page ? hearPage(page, (said) => hear(current, said)) : undefined;
  }, [frame]);
}
