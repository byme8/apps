import { create } from "zustand";

import type { Seen } from "../link/apply";
import { isLeaving } from "../link/leaving";
import { answerFlush, beforeIntent, intend, useSeen } from "../link/store";
import type { Intent, Typed } from "../link/types";
import {
  fill,
  heldCaret,
  holdField,
  isBeingComposed,
  onceComposed,
  putCaret,
  rewrite,
  type Span,
} from "./editing";
import { followCaret, forgetWord } from "./pickers/state";
import { sendEdit } from "./queue/edited";
import { canBeSent } from "./sendable";

type Field = { thread: number | null; number: number; text: string };

export const LONGEST_UNSENT_MS = 300;

const EMPTY: Field = { thread: null, number: 0, text: "" };

let isSendAsked = false;
let waiting: ReturnType<typeof setTimeout> | undefined;

export const useField = create<Field>()(() => EMPTY);

function joined(...texts: string[]): string {
  return texts.filter((text) => text !== "").join("\n");
}

export function forget(): void {
  clearTimeout(waiting);
  waiting = undefined;
}

function takeUnsent(): Typed | null {
  const { thread, number, text } = useField.getState();
  const isUnsent = waiting !== undefined && thread !== null;

  forget();

  return isUnsent ? { thread, composed: number, text } : null;
}

export function sendUnsent(): void {
  const typed = takeUnsent();

  if (typed) {
    intend({ kind: "typed", ...typed });
  }
}

export function type(text: string): void {
  isSendAsked = false;
  useField.setState({ text });

  if (useField.getState().thread !== null) {
    waiting ??= setTimeout(sendUnsent, LONGEST_UNSENT_MS);
  }
}

function put(now: Partial<Field>): void {
  useField.setState(now);
  fill(useField.getState().text);
  forgetWord(useField.getState().text);
}

export function sendMessage(): void {
  const { thread, number, text } = useField.getState();

  if (thread !== null) {
    intend({ kind: "send", thread, composed: number, text });
    put({ text: "" });
  }
}

export function change(span: Span, by: string): string {
  const { text: before } = useField.getState();
  const text = rewrite(span, by) ?? before.slice(0, span.start) + by + before.slice(span.end);

  type(text);
  forgetWord(text);

  return text;
}

export function askToSend(): void {
  isSendAsked = useField.getState().thread === null;
}

function putInFront(front: string, at: { thread: number; number: number }): void {
  const isAlone = front === "" || useField.getState().text === "";
  const kept = heldCaret();
  const pushed = isAlone ? front : `${front}\n`;

  useField.setState(at);

  const text = change({ start: 0, end: 0 }, pushed);

  putCaret(kept && { start: kept.start + pushed.length, end: kept.end + pushed.length });
  forget();
  intend({ kind: "typed", thread: at.thread, composed: at.number, text });
}

function followHeld(): void {
  const { text } = useField.getState();

  forgetWord("");
  followCaret(text, heldCaret()?.end ?? text.length);
}

function move({ scope, composed, messageBox }: Seen): void {
  const { number, text } = composed;
  const { thread: from, text: typed } = useField.getState();
  const thread = scope?.thread ?? null;
  const sends = isSendAsked && text === "" && canBeSent(messageBox, typed.trim() === "");

  sendUnsent();

  if (thread !== null && from === null && typed !== "") {
    putInFront(text, { thread, number });
    followHeld();

    if (sends) {
      sendMessage();
    }
  } else {
    put(thread === null ? EMPTY : { thread, number, text });
  }
}

function heed(seen: Seen): void {
  const { scope, composed } = seen;
  const { thread, number } = useField.getState();
  const now = scope?.thread ?? null;

  if (isBeingComposed() && (thread === null || now === thread)) {
    return;
  }

  if (now !== thread) {
    move(seen);
  } else if (now !== null && composed.number > number) {
    const newer = composed.given.filter((given) => given.number > number);
    const front = joined(...newer.map((given) => given.text));

    if (front === "") {
      useField.setState({ number: composed.number });
    } else {
      putInFront(front, { thread: now, number: composed.number });
    }
  }
}

function sendAll(): void {
  sendUnsent();
  sendEdit();
}

function goBefore(intent: Intent): void {
  if (intent.kind === "send") {
    forget();
  } else if (isLeaving(intent)) {
    sendAll();
  }
}

function takeAll(): Typed | null {
  sendEdit();

  return takeUnsent();
}

export function followTyped(): void {
  useSeen.subscribe(heed);
  onceComposed(() => heed(useSeen.getState()));

  answerFlush(takeAll);

  beforeIntent(goBefore);

  for (const event of ["focusout", "blur", "pagehide"]) {
    window.addEventListener(event, sendAll);
  }
}

export function holdBox(held: HTMLTextAreaElement | null): void {
  holdField(held);
  fill(useField.getState().text);
}
