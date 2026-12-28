import { useEffect } from "react";

import { useSeen } from "../link/store";
import { hold } from "../requests/focus";
import { heldCaret, isWrittenByScript } from "./editing";
import { followInserts } from "./field";
import { onPaste } from "./images/paste";
import { onPickerKey } from "./pickers/keys";
import { PICKER, rowId } from "./pickers/names";
import { hintOf } from "./pickers/rows";
import { followCaret, setFocused, usePicker, useShown } from "./pickers/state";
import { TypingArea } from "./TypingArea";
import { holdBox, type, useField } from "./typed";

const take = (): void => setFocused(true);
const lose = (): void => setFocused(false);

function holdMessage(held: HTMLTextAreaElement): () => void {
  holdBox(held);
  hold("message", held);
  held.addEventListener("focus", take);
  held.addEventListener("blur", lose);
  setFocused(document.activeElement === held);

  return () => {
    held.removeEventListener("focus", take);
    held.removeEventListener("blur", lose);
    lose();
    holdBox(null);
    hold("message", null);
  };
}

function change(text: string): void {
  type(text);

  if (!isWrittenByScript()) {
    followCaret(text, heldCaret()?.end ?? text.length);
  }
}

function followSelection(): () => void {
  const follow = (): void => {
    const { isFocused, seen } = usePicker.getState();
    const { text } = useField.getState();

    if (isFocused && !isWrittenByScript() && seen === text) {
      followCaret(text, heldCaret()?.end ?? text.length);
    }
  };

  document.addEventListener("selectionchange", follow);

  return () => document.removeEventListener("selectionchange", follow);
}

function Hint() {
  const text = useField((field) => field.text);
  const commands = useSeen((seen) => seen.commands);
  const hint = hintOf(text, commands);

  return hint && <p className="pt-1.5 text-muted-foreground text-small">{hint}</p>;
}

export function MessageField({ agent, onEnter }: { agent: string | null; onEnter: () => void }) {
  const { rows, cursor } = useShown();
  const isOpen = rows.length > 0;

  useEffect(followInserts, []);
  useEffect(followSelection, []);

  return (
    <TypingArea
      aria-activedescendant={isOpen ? rowId(cursor) : undefined}
      aria-autocomplete="list"
      aria-controls={isOpen ? PICKER : undefined}
      aria-label="Message"
      onEnter={onEnter}
      onKey={onPickerKey}
      onPaste={onPaste}
      onText={change}
      placeholder={agent ? `Message ${agent}` : "Message"}
      ref={holdMessage}
    >
      <Hint />
    </TypingArea>
  );
}
