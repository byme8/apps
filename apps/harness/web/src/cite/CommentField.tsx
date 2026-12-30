import { Popover } from "@base-ui/react/popover";
import { Button } from "@nobs/ui-kit-web/button";
import { type KeyboardEvent, useEffect, useRef, useState } from "react";

import { intend } from "../link/store";
import { focusField } from "../requests/focus";
import { isCommandEnter, isEnter } from "../requests/keys";
import { FIELD_KEYS, FORK_TIP } from "../shell/words";
import type { Box } from "./bounds";
import { closeField, useCiting } from "./selection";
import type { Target } from "./target";

const POPUP = [
  "flex w-110 max-w-[calc(100vw-16px)] flex-col gap-1.5 rounded-lg border border-border",
  "bg-popover p-2 text-popover-foreground outline-none",
  "shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)] dark:shadow-[0_18px_44px_-18px_rgb(0_0_0/80%)]",
].join(" ");

const FIELD = [
  "field-sizing-content block max-h-[calc(6lh+14px)] min-h-[calc(2lh+14px)] w-full resize-none",
  "rounded-lg border border-ring bg-[var(--control)] px-2.5 py-1.5 text-reading outline-none",
  "ring-[3px] ring-ring/24 placeholder:text-muted-foreground",
].join(" ");

function rectOf({ left, top, right, bottom }: Box): DOMRect {
  return new DOMRect(left, top, right - left, bottom - top);
}

function give(kind: "cite" | "fork", { thread, entry, what }: Target, comment: string): void {
  intend({ kind, thread, entry, what, comment: comment.trim() });
  getSelection()?.empty();
  closeField();
}

function isBlank(comment: string): boolean {
  return comment.trim() === "";
}

function Foot({ target, comment }: { target: Target; comment: string }) {
  return (
    <div className="flex items-center gap-2">
      <p className="min-w-0 flex-1 ps-2 text-muted-foreground text-small">{FIELD_KEYS}</p>
      <Button
        data-tip={FORK_TIP}
        disabled={isBlank(comment)}
        onClick={() => give("fork", target, comment)}
      >
        Ask in a fork
      </Button>
      <Button onClick={() => give("cite", target, comment)}>Add citation</Button>
    </div>
  );
}

function Field({ target }: { target: Target }) {
  const [comment, setComment] = useState("");

  const press = (event: KeyboardEvent): void => {
    const isFork = isCommandEnter(event.nativeEvent);

    if (isEnter(event.nativeEvent)) {
      event.preventDefault();

      if (!isFork || !isBlank(comment)) {
        give(isFork ? "fork" : "cite", target, comment);
      }
    }
  };

  return (
    <>
      <textarea
        aria-label="Comment"
        className={FIELD}
        data-comment=""
        onChange={(event) => setComment(event.target.value)}
        onKeyDown={press}
        placeholder="Add a comment"
        rows={2}
        value={comment}
      />
      <Foot comment={comment} target={target} />
    </>
  );
}

function returnFocus(): () => void {
  return () => {
    setTimeout(focusField);
  };
}

function FieldBeside({ target, near }: { target: Target; near: Box }) {
  const popup = useRef<HTMLDivElement>(null);

  useEffect(returnFocus, []);

  return (
    <Popover.Root modal onOpenChange={(isOpen) => !isOpen && closeField()} open>
      <Popover.Portal>
        <Popover.Positioner
          align="start"
          anchor={{ getBoundingClientRect: () => rectOf(near) }}
          className="z-[130]"
          collisionPadding={8}
          side="bottom"
          sideOffset={4}
        >
          <Popover.Popup
            aria-label="Cite"
            className={POPUP}
            data-cite=""
            data-slot="popover-popup"
            finalFocus={false}
            initialFocus={() => popup.current?.querySelector("textarea") ?? null}
            ref={popup}
          >
            <Field target={target} />
          </Popover.Popup>
        </Popover.Positioner>
      </Popover.Portal>
    </Popover.Root>
  );
}

export function CommentField() {
  const opened = useCiting((citing) => citing.opened);

  return opened && <FieldBeside near={opened.near} target={opened.target} />;
}
