import { create } from "zustand";

import { boxOf, intendInBox, useBox } from "../../link/box";
import { useSeen } from "../../link/store";
import type { AgentCommand, FoundFiles } from "../../link/types";
import { commandRows, fileRow, noteOf, type PickRow } from "./rows";
import { follow, type Followed, goesOn, type Word } from "./word";

type Asked = { first: number; last: number };

export type Picker = Followed & Asked & { isFocused: boolean; chosen: string | null };

export type Shown = {
  word: Word | null;
  rows: PickRow[];
  cursor: number;
  note: string | null;
  isAnswered: boolean;
};

const CLOSED: Shown = { word: null, rows: [], cursor: 0, note: null, isAnswered: false };

export const usePicker = create<Picker>()(() => ({
  seen: "",
  word: null,
  closed: null,
  first: 0,
  last: 0,
  isFocused: false,
  chosen: null,
}));

export function forgetWord(seen: string): void {
  usePicker.setState({ seen, word: null, closed: null, chosen: null });
}

export function followCaret(text: string, caret: number): void {
  const before = usePicker.getState();
  const now = follow(before, text, caret);

  if (now.word === before.word) {
    usePicker.setState(now);

    return;
  }

  const isAsked = now.word?.source === "files";
  const last = before.last + (isAsked ? 1 : 0);
  const first = goesOn(now.word, before.word) ? before.first : last;

  usePicker.setState({ ...now, first, last, chosen: null });

  if (isAsked) {
    const typed = now.word?.typed ?? "";

    intendInBox((thread) => ({
      kind: "compose",
      thread,
      act: { kind: "searchFiles", number: last, typed },
    }));
  }
}

export function setFocused(isFocused: boolean): void {
  usePicker.setState({ isFocused });
}

export function closePicker(): void {
  const { word } = usePicker.getState();

  if (word) {
    usePicker.setState({ word: null, closed: word });
  }
}

export function shownBy(
  picker: Picker,
  commands: AgentCommand[],
  foundFiles: FoundFiles | null,
): Shown {
  const { word, first, last, chosen, isFocused } = picker;

  if (!word || !isFocused) {
    return CLOSED;
  }

  const isOfWord = foundFiles && foundFiles.number >= first && foundFiles.number <= last;
  const found = isOfWord ? foundFiles : null;
  const ofFiles = found?.paths.map(fileRow) ?? [];
  const isCommands = word.source === "commands";
  const rows = isCommands ? commandRows(commands, word.typed) : ofFiles;
  const isAnswered = isCommands || (found?.number === last && found.state === "ready");

  const cursor = Math.max(
    0,
    rows.findIndex(({ written }) => written === chosen),
  );

  return { word, rows, cursor, note: noteOf(word, found, isAnswered), isAnswered };
}

export function shownNow(): Shown {
  const { commands, foundFiles } = boxOf(useSeen.getState());

  return shownBy(usePicker.getState(), commands, foundFiles);
}

export function useShown(): Shown {
  const commands = useBox((box) => box.commands);
  const foundFiles = useBox((box) => box.foundFiles);

  return shownBy(usePicker(), commands, foundFiles);
}
