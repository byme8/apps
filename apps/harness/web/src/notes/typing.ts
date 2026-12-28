import { create } from "zustand";

import { isLeaving } from "../link/leaving";
import { beforeIntent, intend } from "../link/store";
import type { NotesDialog, NotesStep } from "../link/types";

type Notes = {
  dialog: number | null;
  put: number;
  text: string;
  isUnsent: boolean;
  onItsWay: string | null;
};

export const LONGEST_UNSENT_MS = 300;
export const LONGEST_NOTES = 16_000;
export const COUNTED_FROM = 15_000;

const NONE: Notes = { dialog: null, put: 0, text: "", isUnsent: false, onItsWay: null };

let waiting: ReturnType<typeof setTimeout> | undefined;
let heard = "";

export const useNotes = create<Notes>()(() => NONE);

function cleaned(text: string): string {
  return text.trim() === "" ? "" : text;
}

function sent(text: string): void {
  useNotes.setState({ onItsWay: cleaned(text) === heard ? null : cleaned(text) });
}

function forget(): void {
  clearTimeout(waiting);
  waiting = undefined;
  useNotes.setState({ isUnsent: false });
}

export function sendNotes(): void {
  const { dialog, put, text } = useNotes.getState();

  if (waiting !== undefined && dialog !== null) {
    forget();
    sent(text);
    intend({ kind: "notes", dialog, step: { kind: "typed", put, text } });
  }
}

export function typeNotes(text: string, isAtOnce: boolean): void {
  useNotes.setState({ text, isUnsent: true });
  waiting ??= setTimeout(sendNotes, LONGEST_UNSENT_MS);

  if (isAtOnce) {
    sendNotes();
  }
}

export function takeStep(kind: Exclude<NotesStep["kind"], "typed" | "save">): void {
  const { dialog } = useNotes.getState();

  if (dialog !== null) {
    sendNotes();

    if (kind === "useTheirs") {
      useNotes.setState({ onItsWay: null });
    }

    intend({ kind: "notes", dialog, step: { kind } });
  }
}

export function saveNotes(): void {
  const { dialog, put, text } = useNotes.getState();

  if (dialog !== null) {
    forget();
    sent(text);
    intend({ kind: "notes", dialog, step: { kind: "save", put, text } });
  }
}

export function hearNotes({ number, put, text }: NotesDialog): void {
  const mine = useNotes.getState();

  heard = cleaned(text);

  if (mine.dialog !== number) {
    forget();
    useNotes.setState({ dialog: number, put, text, onItsWay: null });

    return;
  }

  if (mine.onItsWay === heard) {
    useNotes.setState({ onItsWay: null });
  }

  if (put === mine.put) {
    return;
  }

  sendNotes();

  if (useNotes.getState().onItsWay === null) {
    useNotes.setState({ put, text });
  } else {
    useNotes.setState({ put });
  }
}

export function forgetNotes(): void {
  forget();
  useNotes.setState(NONE);
}

export function followNotes(): () => void {
  const ended = new AbortController();

  const stop = beforeIntent((intent) => {
    if (isLeaving(intent) || intent.kind === "flushed") {
      sendNotes();
    }
  });

  for (const event of ["blur", "pagehide"]) {
    window.addEventListener(event, sendNotes, { signal: ended.signal });
  }

  return () => {
    stop();
    ended.abort();
    forgetNotes();
  };
}

export function lengthOf(text: string): number {
  return [...cleaned(text)].length;
}
