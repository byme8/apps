import { focusOn } from "@nobs/ui-kit-web/place";

import { boxOf, threadOf } from "../link/box";
import { intend, useSeen } from "../link/store";
import type { Insert } from "../link/types";
import {
  heldCaret,
  heldField,
  isBeingComposed,
  onceComposed,
  putCaret,
  type Span,
} from "./editing";
import { change, forget, useField } from "./typed";

const BLANK = /\s/;

let done = { thread: 0, number: 0 };

export function appendText(text: string): void {
  const { text: before } = useField.getState();
  const end = before.length;
  const isOnNewLine = before === "" || before.endsWith("\n");

  focusOn(heldField());

  const { length } = change({ start: end, end }, isOnNewLine ? text : `\n${text}`);

  putCaret({ start: length, end: length });
}

function put(text: string): string {
  const { text: before } = useField.getState();
  const at: Span = heldCaret() ?? { start: before.length, end: before.length };
  const isApart = at.start === 0 || BLANK.test(before.charAt(at.start - 1));
  const isFollowed = BLANK.test(before.charAt(at.end));

  return change(at, `${isApart ? "" : " "}${text}${isFollowed ? "" : " "}`);
}

function take(thread: number, { number, text }: Insert): void {
  const typed = { thread, composed: useField.getState().number, text: put(text) };

  forget();
  done = { thread, number };
  intend({ kind: "compose", thread, act: { kind: "inserted", number, typed } });
}

function takeAll(): void {
  const seen = useSeen.getState();
  const { thread } = useField.getState();

  if (thread === null || threadOf(seen) !== thread || isBeingComposed()) {
    return;
  }

  const last = done.thread === thread ? done.number : 0;

  for (const insert of boxOf(seen).messageBox.inserts) {
    if (insert.number > last) {
      take(thread, insert);
    }
  }
}

export function followInserts(): () => void {
  const forgetComposed = onceComposed(takeAll);
  const unsubscribe = useSeen.subscribe(takeAll);

  takeAll();

  return () => {
    forgetComposed();
    unsubscribe();
  };
}
