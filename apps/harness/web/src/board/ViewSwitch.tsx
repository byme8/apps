import { Toggle } from "@nobs/ui-kit-web/toggle";
import { ToggleGroup } from "@nobs/ui-kit-web/toggle-group";
import { Columns3Icon, MessageSquareIcon } from "lucide-react";

import { useSeen } from "../link/store";
import { useNarrow } from "../shell/over";
import { showBoard, showMain } from "./acts";
import { NO_LEADER } from "./words";

type View = "conversation" | "board";

export function ViewSwitch() {
  const { isOn, main } = useSeen((seen) => seen.apparatus);
  const open = useSeen(({ scope }) => scope?.thread ?? null);
  const isNarrow = useNarrow();

  if (!isOn || (open !== null && open !== main)) {
    return null;
  }

  const shortTip = isNarrow ? "Conversation" : undefined;

  const pick = ([view]: View[]): void => {
    if (view) {
      (view === "board" ? showBoard : showMain)();
    }
  };

  return (
    <ToggleGroup<View>
      aria-label="Main agent"
      className="ms-1"
      onValueChange={pick}
      value={[open === null ? "board" : "conversation"]}
    >
      <Toggle<View>
        aria-label="Conversation"
        data-tip={main === null ? NO_LEADER : shortTip}
        disabled={main === null}
        value="conversation"
      >
        {isNarrow ? <MessageSquareIcon className="size-4" /> : "Conversation"}
      </Toggle>
      <Toggle<View> aria-label="Board" data-tip={isNarrow ? "Board" : undefined} value="board">
        {isNarrow ? <Columns3Icon className="size-4" /> : "Board"}
      </Toggle>
    </ToggleGroup>
  );
}
