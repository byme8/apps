import type { Change, Dialog, Intent, NotesDialog } from "../../../../web/src/link/types";
import type { State } from "./listed";

type Shown = Extract<Dialog, { kind: "notes" }>;
type Heard = Extract<Intent, { kind: "notes" }>;

const LINE = "“Plan” changed these notes while you were writing:";

export type Desk = { saved: string; dialog: NotesDialog | null };

function shownAs(state: State, desk: Desk): Change[] {
  const { dialog, saved } = desk;
  const canSave = dialog !== null && !dialog.theirs && !dialog.isGone && dialog.text !== saved;

  state.dialog = dialog ? ({ kind: "notes", ...dialog, canSave } satisfies Shown) : null;

  return [{ kind: "dialog", dialog: state.dialog }];
}

export function openNotes(state: State, desk: Desk, text: string): Change[] {
  const shut = { theirs: null, isGone: false, isLeaving: false, canSave: false };

  desk.saved = text;
  desk.dialog = { number: 50, group: 1, name: "Release", text, put: 1, ...shut };

  return shownAs(state, desk);
}

export function byAgent(state: State, desk: Desk, text: string): Change[] {
  const { dialog, saved } = desk;

  desk.saved = text;

  if (dialog && dialog.text === saved) {
    desk.dialog = { ...dialog, text, put: dialog.put + 1 };
  } else if (dialog) {
    desk.dialog = { ...dialog, theirs: { line: LINE, text } };
  }

  return shownAs(state, desk);
}

export function goes(state: State, desk: Desk): Change[] {
  desk.dialog = desk.dialog && { ...desk.dialog, isGone: true };

  return shownAs(state, desk);
}

function stepped(desk: Desk, dialog: NotesDialog, { step }: Heard): NotesDialog | null {
  switch (step.kind) {
    case "typed":
      return { ...dialog, text: step.text };
    case "save":
      desk.saved = step.text;

      return null;
    case "useTheirs":
      return { ...dialog, text: desk.saved, put: dialog.put + 1, theirs: null };
    case "keepMine":
      return { ...dialog, theirs: null };
    case "leave":
      return dialog.text === desk.saved ? null : { ...dialog, isLeaving: true };
    case "keepEditing":
      return { ...dialog, isLeaving: false };
    case "discard":
      return null;
  }
}

export function answerNotes(state: State, desk: Desk, heard: Heard): Change[] {
  if (!desk.dialog) {
    return [];
  }

  desk.dialog = stepped(desk, desk.dialog, heard);

  return shownAs(state, desk);
}
