import { Button } from "@nobs/ui-kit-web/button";

import { intendHere, useSeen } from "../../link/store";
import type { Waiting } from "../../link/types";
import { focusField, keepFocus } from "../../requests/focus";
import { useIsShort, usePlace } from "../../requests/view";
import { EditField } from "./EditField";
import { Message } from "./Message";
import { countOf } from "./words";

const LIST = [
  "flex min-h-0 flex-col items-end gap-3 overflow-y-auto overscroll-contain",
  "[scrollbar-gutter:stable]",
].join(" ");

const LINE = "flex w-full flex-col items-end gap-1";

function sendNext(): void {
  intendHere((thread) => ({ kind: "compose", thread, act: { kind: "sendNext" } }));
  focusField();
}

function Held({ waiting }: { waiting: Waiting }) {
  const { why, refusal, canSendNext } = waiting;

  return (
    <div className="flex shrink-0 items-center justify-end gap-2 pe-1">
      <span className="truncate text-muted-foreground text-small" data-tip={why ?? undefined}>
        {countOf(waiting)}
      </span>
      <span className="shrink-0" data-tip={refusal ?? why ?? undefined}>
        <Button
          className="h-7 text-sm"
          disabled={!canSendNext}
          onClick={sendNext}
          onMouseDown={keepFocus}
          tabIndex={0}
          variant="default"
        >
          Send next
        </Button>
      </span>
    </div>
  );
}

export function Queue() {
  const waiting = useSeen((seen) => seen.messageBox.queue);
  const thread = useSeen((seen) => seen.scope?.thread);
  const isUnfolded = usePlace()?.isFolded === false;
  const isTight = useIsShort() && isUnfolded;
  const { messages, editing, isHeld, hasSteering, canSteer } = waiting;

  if (thread === undefined || messages.length === 0 || (isTight && !editing)) {
    return null;
  }

  return (
    <section
      aria-label={countOf(waiting)}
      className="column flex max-h-[30vh] min-h-0 shrink-0 flex-col gap-2 pb-2"
    >
      {isHeld && <Held waiting={waiting} />}
      <ol className={LIST}>
        {messages.map((message, at) => (
          <li className={LINE} key={`${String(thread)} ${String(message.key)}`}>
            {editing?.key === message.key ? (
              <EditField editing={editing} key={editing.key} thread={thread} />
            ) : (
              <Message
                canSteer={canSteer}
                hasSteering={hasSteering}
                isEditingOne={editing !== null}
                message={message}
                number={at + 1}
              />
            )}
          </li>
        ))}
      </ol>
    </section>
  );
}
