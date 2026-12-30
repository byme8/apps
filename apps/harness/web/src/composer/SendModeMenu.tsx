import { Button } from "@nobs/ui-kit-web/button";
import { ChoiceMenu } from "@nobs/ui-kit-web/choice-menu";
import { ChevronDownIcon } from "lucide-react";

import { intendHere } from "../link/store";
import type { SendMode } from "../link/types";
import { focusField } from "../requests/focus";

const PICK = "Choose what Enter does while the agent works";

const MODES = [
  { value: "queue", name: "Queue: send when the turn ends" },
  { value: "steer", name: "Steer: send into the running turn" },
].map((mode) => ({ ...mode, description: null }));

function pickMode(value: string): void {
  const mode: SendMode = value === "steer" ? "steer" : "queue";

  intendHere((thread) => ({ kind: "compose", thread, act: { kind: "pickSendMode", mode } }));
}

export function SendModeMenu({ mode }: { mode: SendMode }) {
  return (
    <ChoiceMenu
      groups={[{ name: null, levels: MODES }]}
      label={PICK}
      onGone={focusField}
      onPick={pickMode}
      value={mode}
    >
      <Button aria-label={PICK} data-tip={PICK} size="icon-sm" tabIndex={0} variant="ghost-muted">
        <ChevronDownIcon />
      </Button>
    </ChoiceMenu>
  );
}
