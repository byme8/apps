import { useEffect } from "react";

import { nameOfBox } from "../board/words";
import { useBox, useInNewTask, useIsUnder } from "../link/box";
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

function holdAs(name: "message" | "newTask", held: HTMLTextAreaElement): () => void {
  holdBox(held);
  hold(name, held);
  held.addEventListener("focus", take);
  held.addEventListener("blur", lose);
  setFocused(document.activeElement === held);

  return () => {
    held.removeEventListener("focus", take);
    held.removeEventListener("blur", lose);
    lose();
    holdBox(null);
    hold(name, null);
  };
}

const holdMessage = (held: HTMLTextAreaElement) => holdAs("message", held);
const holdNewTask = (held: HTMLTextAreaElement) => holdAs("newTask", held);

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
  const commands = useBox((box) => box.commands);
  const hint = hintOf(text, commands);

  return hint && <p className="pt-1.5 text-muted-foreground text-small">{hint}</p>;
}

export function MessageField({ agent, onEnter }: { agent: string | null; onEnter: () => void }) {
  const { rows, cursor } = useShown();
  const isUnder = useIsUnder();
  const isInTask = useInNewTask();
  const forkOf = useSeen(({ newTask }) => newTask?.forkOf ?? null);
  const isOpen = rows.length > 0 && !isUnder;
  const holdOwn = isInTask ? holdNewTask : holdMessage;
  const ofAgent = agent ? `Message ${agent}` : "Message";

  useEffect(() => (isUnder ? undefined : followInserts()), [isUnder]);
  useEffect(() => (isUnder ? undefined : followSelection()), [isUnder]);

  return (
    <TypingArea
      aria-activedescendant={isOpen ? rowId(cursor) : undefined}
      aria-autocomplete="list"
      aria-controls={isOpen ? PICKER : undefined}
      aria-label={isInTask ? nameOfBox(forkOf) : "Message"}
      onEnter={onEnter}
      onKey={onPickerKey}
      onPaste={onPaste}
      onText={change}
      placeholder={isInTask ? "Describe a problem or a task" : ofAgent}
      ref={isUnder ? undefined : holdOwn}
    >
      {!isUnder && <Hint />}
    </TypingArea>
  );
}
