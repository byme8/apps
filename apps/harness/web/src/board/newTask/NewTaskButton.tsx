import { Button } from "@nobs/ui-kit-web/button";
import { Kbd } from "@nobs/ui-kit-web/kbd";
import { PlusIcon } from "lucide-react";

import { useSeen } from "../../link/store";
import { keepFocus } from "../../requests/focus";
import { useNarrow } from "../../shell/over";
import { NO_LEADER } from "../words";
import { openNewTask } from "./opening";

const TIP = "Give the main agent a task";

export function NewTaskButton() {
  const { isOn, main } = useSeen((seen) => seen.apparatus);
  const isMainOpen = useSeen(({ scope }) => main !== null && scope?.thread === main);
  const isNarrow = useNarrow();

  if (!isOn || isMainOpen) {
    return null;
  }

  return (
    <Button
      aria-disabled={main === null || undefined}
      aria-label="New task"
      data-tip={main === null ? NO_LEADER : `${TIP} (Shift Shift)`}
      onClick={openNewTask}
      onMouseDown={keepFocus}
      size={isNarrow ? "icon-sm" : "sm"}
      variant="ghost-muted"
    >
      {isNarrow ? (
        <PlusIcon />
      ) : (
        <>
          New task
          <Kbd className="max-[760px]:hidden">Shift Shift</Kbd>
        </>
      )}
    </Button>
  );
}
