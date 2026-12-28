import { flushSync } from "react-dom";

import { intendHere, useSeen } from "../link/store";
import type { TerminalAct, TerminalPanel } from "../link/types";
import { closeOver, useOver } from "../shell/over";
import { focusMessage } from "../shell/places";

const FIELD = "[data-shell] textarea";

let wanted: number | null = null;
let hidden: TerminalPanel | null = null;

function act(what: TerminalAct): void {
  intendHere((thread) => ({ kind: "terminal", thread, act: what }));
}

function shown(): TerminalPanel | null {
  const { terminal } = useSeen.getState();

  return terminal === hidden ? null : terminal;
}

function show(): void {
  if (useOver.getState().isOver) {
    flushSync(closeOver);
  }

  document.querySelector<HTMLElement>(FIELD)?.focus();

  if (!shown()) {
    hidden = null;
    wanted = useSeen.getState().scope?.thread ?? null;
    act({ kind: "open" });
  }
}

function hide(): void {
  hidden = shown();
  wanted = null;
  act({ kind: "hide" });
  focusMessage();
}

export function takesFocus(thread: number): boolean {
  const isWanted = wanted === thread;

  wanted = null;

  return isWanted;
}

export function toggleByKey(): void {
  if (document.activeElement?.closest("[data-shell]")) {
    hide();
  } else {
    show();
  }
}

export function toggleByButton(): void {
  if (shown()) {
    hide();
  } else {
    show();
  }
}

export function giveFocusBack(): void {
  setTimeout(() => {
    if (document.activeElement === document.body && !useSeen.getState().dialog) {
      focusMessage();
    }
  });
}
