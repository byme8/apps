import type { ComponentProps, KeyboardEvent, MouseEvent } from "react";

import { useInNewTask } from "../link/box";
import { useIsShort } from "../requests/view";
import { pressIn, type Typing } from "./keys";
import { fieldClass } from "./surface";

type TypingAreaProps = Omit<ComponentProps<"textarea">, "onChange" | "onKeyDown"> &
  Typing & { onText: (text: string) => void };

function focusWithin(event: MouseEvent<HTMLElement>): void {
  if (event.target === event.currentTarget) {
    event.preventDefault();
    event.currentTarget.querySelector("textarea")?.focus();
  }
}

function keepEndInView(field: HTMLTextAreaElement): void {
  if (field.selectionEnd === field.value.length) {
    field.scrollTop = field.scrollHeight;
  }
}

export function TypingArea({ children, onText, onEnter, onKey, ...field }: TypingAreaProps) {
  const isInPane = !useInNewTask();
  const isShort = useIsShort() && isInPane;

  const onKeyDown = ({ currentTarget, nativeEvent }: KeyboardEvent<HTMLTextAreaElement>): void => {
    pressIn(currentTarget, nativeEvent, onKey ? { onEnter, onKey } : { onEnter });
  };

  return (
    <div className="cursor-text px-4 pt-4 pb-2" onMouseDown={focusWithin}>
      <textarea
        className={fieldClass(isShort)}
        onChange={({ target }) => {
          keepEndInView(target);
          onText(target.value);
        }}
        onKeyDown={onKeyDown}
        rows={1}
        {...field}
      />
      {children}
    </div>
  );
}
