import { Button } from "@nobs/ui-kit-web/button";
import { SquareIcon } from "lucide-react";
import type { MouseEvent } from "react";

import { intendHere } from "../link/store";
import { focusFieldAfterKey, keepFocus } from "../requests/focus";

export function StopButton() {
  const stop = (event: MouseEvent): void => {
    intendHere((thread) => ({ kind: "stop", thread }));
    focusFieldAfterKey(event);
  };

  return (
    <Button
      aria-label="Stop"
      className="sm:size-8"
      onClick={stop}
      onMouseDown={keepFocus}
      size="icon-sm-pill"
      tabIndex={0}
      title="Stop"
      variant="stop"
    >
      <SquareIcon fill="currentColor" className="size-2.5" />
    </Button>
  );
}
