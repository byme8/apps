import { IS_MAC } from "../keys";
import { change } from "../typed";
import type { PickRow } from "./rows";
import { closePicker, type Shown, shownNow, usePicker } from "./state";

type Pressed = Pick<KeyboardEvent, "key" | "code" | "altKey" | "ctrlKey" | "metaKey" | "shiftKey">;

const STEPS: Record<string, -1 | 1> = { ArrowUp: -1, ArrowDown: 1 };
const BY_CONTROL: Record<string, -1 | 1> = { KeyP: -1, KeyN: 1 };

function stepOf({ key, code, altKey, ctrlKey, metaKey, shiftKey }: Pressed): -1 | 1 | undefined {
  if (altKey || metaKey || shiftKey) {
    return undefined;
  }

  return (ctrlKey && IS_MAC ? BY_CONTROL[code] : undefined) ?? (ctrlKey ? undefined : STEPS[key]);
}

function isOpen({ word, rows }: Shown): boolean {
  return word?.source === "files" || rows.length > 0;
}

function takesKeys(shown: Shown): boolean {
  return isOpen(shown) && !(shown.isAnswered && shown.rows.length === 0);
}

export function pick(row: PickRow): void {
  const { word, seen } = usePicker.getState();

  if (word) {
    const end = word.end + (seen.startsWith(" ", word.end) ? 1 : 0);

    change({ start: word.start, end }, `${row.written} `);
  }
}

function step({ rows, cursor }: Shown, by: -1 | 1): void {
  const row = rows[Math.min(Math.max(cursor + by, 0), rows.length - 1)];

  usePicker.setState({ chosen: row?.written ?? null });
}

export function onPickerKey(pressed: Pressed): boolean {
  const { key, altKey, ctrlKey, metaKey, shiftKey } = pressed;
  const shown = shownNow();
  const by = stepOf(pressed);

  if (!isOpen(shown) || (!by && (altKey || ctrlKey || metaKey || shiftKey))) {
    return false;
  }

  if (key === "Escape") {
    closePicker();

    return true;
  }

  if (!takesKeys(shown)) {
    return false;
  }

  if (by) {
    step(shown, by);
  } else if (key === "Enter" || key === "Tab") {
    const row = shown.isAnswered ? shown.rows[shown.cursor] : undefined;

    if (row) {
      pick(row);
    }
  } else {
    return false;
  }

  return true;
}
