import { Button } from "@nobs/ui-kit-web/button";
import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";
import { XIcon } from "lucide-react";
import { type KeyboardEvent, useEffect, useLayoutEffect, useRef } from "react";

import { intendInBox, useBox, useBoxThread, useInNewTask } from "../link/box";
import type { Citation } from "../link/types";
import { focusField } from "../requests/focus";
import { isEnter } from "../requests/keys";
import { Card } from "./Card";
import { followComments, forgetComment, useComment, writeComment } from "./comments";
import { useStackHeight } from "./room";

const COMMENT = [
  "field-sizing-content block max-h-[calc(6lh+14px)] min-h-[calc(1lh+14px)] w-full resize-none",
  "rounded-md border border-transparent bg-transparent px-2 py-1.5 text-reading outline-none",
  "placeholder:text-muted-foreground hover:border-input focus:border-ring",
].join(" ");

const LARGEST_IN_TASK = 200;

function Comment({ citation }: { citation: Citation }) {
  const thread = useBoxThread();
  const text = useComment(citation);

  const press = (event: KeyboardEvent): void => {
    const isEscape = event.key === "Escape" && !isOfInputMethod(event.nativeEvent);

    if (isEnter(event.nativeEvent) || isEscape) {
      event.preventDefault();
      focusField();
    }
  };

  return (
    <textarea
      aria-label={`Comment on ${citation.source}`}
      className={COMMENT}
      data-comment=""
      onChange={({ target }) => {
        if (thread !== null) {
          writeComment(thread, citation.id, target.value);
        }
      }}
      onKeyDown={press}
      placeholder="Add a comment"
      rows={1}
      value={text}
    />
  );
}

function Remove({ citation, number }: { citation: number; number: number }) {
  return (
    <Button
      aria-label={`Remove citation ${number}`}
      className="absolute end-1 top-1"
      data-tip="Remove"
      onClick={() => {
        forgetComment(citation);
        intendInBox((thread) => ({ kind: "uncite", thread, citation }));
        focusField();
      }}
      size="icon-xs"
      variant="ghost-muted"
    >
      <XIcon className="size-3.5" />
    </Button>
  );
}

function Stack({ citations }: { citations: Citation[] }) {
  const stack = useRef<HTMLDivElement>(null);
  const shared = useStackHeight(stack);
  const maxHeight = useInNewTask() ? LARGEST_IN_TASK : shared;
  const last = citations.at(-1)?.id;

  useEffect(followComments, []);

  useLayoutEffect(() => {
    stack.current?.scrollTo({ top: stack.current.scrollHeight });
  }, [last]);

  return (
    <div
      aria-label="Citations"
      className="mx-3 mt-3 flex flex-col gap-2 overflow-y-auto overscroll-contain"
      ref={stack}
      role="group"
      style={{ maxHeight }}
    >
      {citations.map((citation, at) => (
        <Card
          action={<Remove citation={citation.id} number={at + 1} />}
          citation={citation}
          comment={<Comment citation={citation} />}
          key={citation.id}
          number={at + 1}
        />
      ))}
    </div>
  );
}

export function Cards() {
  const citations = useBox((box) => box.citations);

  return citations.length > 0 && <Stack citations={citations} />;
}
