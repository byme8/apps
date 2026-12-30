import { Textarea } from "@nobs/ui-kit-web/textarea";
import type { KeyboardEvent } from "react";

import type { ConsoleState } from "../link/types";
import { isEnter } from "../requests/keys";
import { SMALL } from "../settings/layout";
import { end, say } from "./acts";
import { Endings } from "./Endings";
import { keepHere, useHere } from "./keep";
import { Press } from "./Reason";

const LABEL = "Reply as the agent";

export function Reply({ state: { hint, thread, why } }: { state: ConsoleState }) {
  const text = useHere((kept) => kept.reply);
  const isOff = why.act !== null;

  const press = (event: KeyboardEvent): void => {
    if (isEnter(event.nativeEvent)) {
      event.preventDefault();
      say();
    }
  };

  return (
    <div className="shrink-0 space-y-1.5 border-border/60 border-t px-4 py-3">
      <div className="flex items-end gap-2">
        <Textarea
          aria-disabled={isOff}
          aria-label={LABEL}
          autoFocus
          data-reply=""
          onChange={({ target }) => keepHere(() => ({ reply: target.value }))}
          onKeyDown={press}
          placeholder={LABEL}
          readOnly={isOff}
          value={text}
        />
        <div className="flex shrink-0">
          <Press onPress={() => end("endTurn")} why={why.end}>
            End turn
          </Press>
          <Endings key={thread} why={why} />
        </div>
      </div>
      <p className={SMALL}>{hint}</p>
    </div>
  );
}
