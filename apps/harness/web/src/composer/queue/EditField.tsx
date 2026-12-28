import { type ComponentProps, useEffect, useRef } from "react";

import type { Editing } from "../../link/types";
import { focusField } from "../../requests/focus";
import { pressIn } from "../keys";
import { keepEdit, restoreEdit, typeEdit } from "./edited";

const FIELD = [
  "field-sizing-content block max-h-[calc(6lh+16px)] w-full resize-none rounded-lg border",
  "border-input bg-background px-3 py-2 text-reading outline-none ring-ring/24",
  "focus-visible:border-ring focus-visible:ring-[3px] dark:bg-input/32",
].join(" ");

let isWanted = false;

export function wantEditFocus(): void {
  isWanted = true;
}

function useWantedFocus() {
  const field = useRef<HTMLTextAreaElement>(null);

  useEffect(() => {
    const held = field.current;

    if (held && isWanted) {
      isWanted = false;
      held.focus();
      held.setSelectionRange(held.value.length, held.value.length);
      held.scrollTo({ top: held.scrollHeight });
    }
  }, []);

  return field;
}

export function EditField({ editing, thread }: { editing: Editing; thread: number }) {
  const field = useWantedFocus();
  const { key, text } = editing;

  const onKey = ({ key: pressed }: KeyboardEvent): boolean => {
    if (pressed === "Escape") {
      restoreEdit({ thread, key });
      focusField();
    }

    return pressed === "Escape";
  };

  const onEnter = (): void => {
    keepEdit({ thread, key, text: field.current?.value ?? text });
    focusField();
  };

  const onKeyDown: ComponentProps<"textarea">["onKeyDown"] = ({ currentTarget, nativeEvent }) => {
    pressIn(currentTarget, nativeEvent, { onEnter, onKey });
  };

  return (
    <textarea
      aria-label="Waiting message"
      className={FIELD}
      defaultValue={text}
      onChange={({ target }) => typeEdit({ thread, key, text: target.value })}
      onKeyDown={onKeyDown}
      ref={field}
      rows={1}
    />
  );
}
