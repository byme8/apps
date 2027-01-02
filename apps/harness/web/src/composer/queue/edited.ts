import { intend } from "../../link/store";
import type { BoxAct } from "../../link/types";

type Edited = { thread: number; key: number; text: string };

export const LONGEST_UNSENT_EDIT_MS = 300;

let unsent: Edited | null = null;
let waiting: ReturnType<typeof setTimeout> | undefined;

function forget(): void {
  clearTimeout(waiting);
  waiting = undefined;
  unsent = null;
}

function tell(thread: number, act: BoxAct): void {
  intend({ kind: "compose", thread, act });
}

export function sendEdit(): void {
  if (unsent) {
    const { thread, key, text } = unsent;

    forget();
    tell(thread, { kind: "typeEdit", key, text });
  }
}

export function typeEdit(edited: Edited): void {
  unsent = edited;
  waiting ??= setTimeout(sendEdit, LONGEST_UNSENT_EDIT_MS);
}

export function keepEdit({ thread, key, text }: Edited): void {
  forget();
  tell(thread, { kind: "keepEdit", key, text });
}

export function restoreEdit({ thread, key }: Omit<Edited, "text">): void {
  forget();
  tell(thread, { kind: "restoreEdit", key });
}

export function focusEdit(): void {
  document.querySelector<HTMLElement>('main textarea[aria-label="Waiting message"]')?.focus();
}
