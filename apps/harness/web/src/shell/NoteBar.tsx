import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import { XIcon } from "lucide-react";
import type { MouseEvent } from "react";

import { intend } from "../link/store";
import type { Note } from "../link/types";
import { focusFieldAfterKey } from "../requests/focus";

const STRIP = "flex w-full shrink-0 items-start gap-2 bg-card py-1 pr-2 pl-3 text-small";
const TEXT = "readable min-w-0 flex-1 whitespace-pre-line wrap-anywhere py-1.5";

function hide(event: MouseEvent): void {
  intend({ kind: "hideNote" });
  focusFieldAfterKey(event);
}

export function NoteBar({ note: { text, isFailure, canHide } }: { note: Note }) {
  const color = isFailure ? "text-destructive-foreground" : "text-muted-foreground";

  return (
    <div className={STRIP} data-testid="note" role={isFailure ? "alert" : "status"}>
      <p className={cn(TEXT, "max-h-28 overflow-y-auto", color)}>{text}</p>
      {canHide && (
        <Button
          aria-label="Hide note"
          data-tip="Hide"
          onClick={hide}
          size="icon-sm"
          variant="ghost-muted"
        >
          <XIcon />
        </Button>
      )}
    </div>
  );
}
