import { Button } from "@nobs/ui-kit-web/button";
import { SquareTerminalIcon } from "lucide-react";
import { useLayoutEffect } from "react";

import { useSeen } from "../link/store";
import { provide } from "../shell/keys";
import { toggleByButton, toggleByKey } from "./acts";

export function TerminalButton() {
  const isOpen = useSeen(({ terminal }) => terminal !== null);

  useLayoutEffect(() => provide("terminal", toggleByKey), []);

  return (
    <Button
      aria-label="Terminal"
      aria-pressed={isOpen}
      data-pressed={isOpen ? "" : undefined}
      data-tip="Terminal (Ctrl+`)"
      onClick={toggleByButton}
      size="icon-sm"
      variant="ghost-muted"
    >
      <SquareTerminalIcon />
    </Button>
  );
}
