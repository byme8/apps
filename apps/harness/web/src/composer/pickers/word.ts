import type { Span } from "../editing";

export type Word = Span & { source: "commands" | "files"; written: string; typed: string };

export type Followed = { seen: string; word: Word | null; closed: Word | null };

const BLANK = /\s/;
const QUOTE = '"';
const QUOTES_AROUND = /^"+|"+$/g;

function lengthUntil(text: string, stop: RegExp | string): number {
  const at = typeof stop === "string" ? text.indexOf(stop) : text.search(stop);

  return at < 0 ? text.length : at;
}

function commandAt(text: string, caret: number): Word | null {
  const end = text.startsWith("/") ? lengthUntil(text, BLANK) : 0;

  if (caret < 1 || caret > end) {
    return null;
  }

  const written = text.slice(0, end);

  return { source: "commands", start: 0, end, written, typed: text.slice(1, caret) };
}

function markBefore(before: string): number {
  for (let at = before.lastIndexOf("@"); at >= 0; at = before.lastIndexOf("@", at - 1)) {
    if (at === 0 || BLANK.test(before.charAt(at - 1))) {
      return at;
    }
  }

  return -1;
}

function quotedLength(written: string, caret: number): number {
  const line = written.slice(1, 1 + lengthUntil(written.slice(1), "\n"));
  const closing = line.indexOf(QUOTE);

  return closing >= 0 ? closing + 2 : Math.min(Math.max(caret, 1), 1 + line.length);
}

function fileAt(text: string, caret: number): Word | null {
  const start = markBefore(text.slice(0, caret));

  if (start < 0) {
    return null;
  }

  const path = start + 1;
  const after = text.slice(path);
  const isQuoted = after.startsWith(QUOTE);
  const end = path + (isQuoted ? quotedLength(after, caret - path) : lengthUntil(after, BLANK));
  const typed = text.slice(path, caret).replaceAll(QUOTES_AROUND, "");

  if (caret > end) {
    return null;
  }

  return { source: "files", start, end, written: text.slice(start, end), typed };
}

export function wordAt(text: string, caret: number): Word | null {
  return commandAt(text, caret) ?? fileAt(text, caret);
}

function isSame(one: Word, other: Word): boolean {
  return one.start === other.start && one.written === other.written;
}

export function goesOn(now: Word | null, before: Word | null): boolean {
  return now?.start === before?.start && now?.source === before?.source;
}

function isUnchanged(now: Word | null, before: Word | null): boolean {
  return goesOn(now, before) && now?.written === before?.written && now?.typed === before?.typed;
}

export function follow(before: Followed, text: string, caret: number): Followed {
  const found = wordAt(text, caret);
  const wasTyped = before.seen !== text;
  const isReopened = found && before.closed && !isSame(found, before.closed);
  const closed = isReopened ? null : before.closed;
  const isOpen = before.word !== null && goesOn(found, before.word);
  const now = closed === null && (wasTyped || isOpen) ? found : null;
  const word = isUnchanged(now, before.word) ? before.word : now;

  return { seen: text, word, closed };
}
