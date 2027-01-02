import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import { focusOn } from "@nobs/ui-kit-web/place";
import { type KeyboardEvent, useEffect, useRef } from "react";

import { useSeen } from "../../link/store";
import type { BoardCard } from "../../link/types";
import { go, keepBack } from "../acts";
import { SMALL_BUTTON } from "./looks";
import { once } from "./once";

const AREA =
  "flex min-w-0 flex-col gap-1.5 rounded-md border border-border bg-background p-2 text-small";

const TEXT = [
  "max-h-40 select-text overflow-y-auto overscroll-contain whitespace-pre-line wrap-anywhere",
].join(" ");

const SEND = "h-auto min-h-6 max-w-full py-0.5 shrink whitespace-normal text-start sm:h-auto";

type AskProps = { card: BoardCard; className?: string };
type AskedProps = AskProps & { text: string };

function stay(thread: number): void {
  focusOn(document.querySelector<HTMLElement>(`[data-go="${String(thread)}"]`));
  keepBack();
}

export function Ask(props: AskProps) {
  const { thread } = props.card;

  const text = useSeen(({ boardGoing }) => {
    return boardGoing.ask?.thread === thread ? boardGoing.ask.text : null;
  });

  return text === null ? null : <Asked {...props} text={text} />;
}

function Asked({ card: { thread, title, go: words }, className, text }: AskedProps) {
  const cancel = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    focusOn(cancel.current);
    cancel.current?.scrollIntoView({ block: "nearest" });
  }, []);

  const onKeyDown = (event: KeyboardEvent): void => {
    if (event.key === "Escape") {
      event.preventDefault();
      stay(thread);
    }
  };

  return (
    <fieldset
      aria-label={`Go on with ${title}?`}
      className={cn(AREA, className)}
      onKeyDown={onKeyDown}
      onPointerDown={(event) => event.stopPropagation()}
    >
      <p className={TEXT}>{text}</p>
      <div className="flex flex-wrap gap-1.5">
        <Button
          className={cn(SMALL_BUTTON, SEND)}
          onClick={once(() => go(thread, true))}
          variant="default"
        >
          Send “{words}”
        </Button>
        <Button className={SMALL_BUTTON} onClick={() => stay(thread)} ref={cancel}>
          Cancel
        </Button>
      </div>
    </fieldset>
  );
}
