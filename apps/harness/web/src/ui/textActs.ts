import { intend } from "../link/store";
import { isMac } from "../shell/words";

export type TextField = HTMLInputElement | HTMLTextAreaElement;

export type TextAct = "undo" | "redo" | "cut" | "copy" | "paste" | "delete" | "selectAll";

type Entry = { act: TextAct; label: string; keys: string; isFirst: boolean };

const TYPES = new Set(["text", "search", "url", "email", "tel", "password", "number"]);

function entry(act: TextAct, label: string, keys: [mac: string, other: string]): Entry {
  return { act, label, keys: keys[isMac ? 0 : 1], isFirst: act === "cut" || act === "selectAll" };
}

export const ENTRIES: Entry[] = [
  entry("undo", "Undo", ["Cmd+Z", "Ctrl+Z"]),
  entry("redo", "Redo", ["Cmd+Shift+Z", "Ctrl+Y"]),
  entry("cut", "Cut", ["Cmd+X", "Ctrl+X"]),
  entry("copy", "Copy", ["Cmd+C", "Ctrl+C"]),
  entry("paste", "Paste", ["Cmd+V", "Ctrl+V"]),
  entry("delete", "Delete", ["Delete", "Del"]),
  entry("selectAll", "Select all", ["Cmd+A", "Ctrl+A"]),
];

export function fieldAt(target: EventTarget | null): TextField | null {
  const isField =
    target instanceof HTMLTextAreaElement ||
    (target instanceof HTMLInputElement && TYPES.has(target.type));

  return isField && !target.disabled ? target : null;
}

export function possible(field: TextField): Set<TextAct> {
  const hasSelection = field.selectionStart !== field.selectionEnd;
  const isEditable = !field.readOnly;

  const can: Record<TextAct, boolean> = {
    undo: isEditable && document.queryCommandEnabled("undo"),
    redo: isEditable && document.queryCommandEnabled("redo"),
    cut: isEditable && hasSelection,
    copy: hasSelection,
    paste: isEditable,
    delete: isEditable && hasSelection,
    selectAll: field.value !== "",
  };

  return new Set(ENTRIES.map(({ act }) => act).filter((act) => can[act]));
}

export type Selected = { start: number | null; end: number | null };

export function carryOut(act: TextAct, field: TextField, { start, end }: Selected): void {
  field.focus({ preventScroll: true });

  if (start !== null) {
    field.setSelectionRange(start, end);
  }

  if (act === "paste") {
    intend({ kind: "paste" });
  } else {
    document.execCommand(act);
  }
}

export function backTo(field: TextField): void {
  const { activeElement } = document;
  const isAtRest = activeElement === document.body || !!activeElement?.closest('[role="menu"]');
  const { selectionStart, selectionEnd } = field;

  if (field.isConnected && isAtRest) {
    field.focus({ preventScroll: true });
    field.setSelectionRange(selectionStart, selectionEnd);
  }
}
