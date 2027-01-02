import { Button } from "@nobs/ui-kit-web/button";

import { useSeen } from "../link/store";
import { openNewTask } from "./newTask/opening";
import { NO_LEADER } from "./words";

const HOW = "Describe a task to the main agent. Each thread it starts is a card here.";

const AREA = [
  "flex min-h-0 flex-1 flex-col items-center justify-center gap-3 p-4 text-center outline-none",
].join(" ");

export function NoTasks() {
  const hasMain = useSeen(({ apparatus }) => apparatus.main !== null);

  return (
    <div className={AREA} data-home={hasMain ? undefined : ""} tabIndex={hasMain ? undefined : -1}>
      <div>
        <p className="font-medium text-sm">No tasks yet</p>
        <p className="readable mt-1 text-muted-foreground text-sm">{hasMain ? HOW : NO_LEADER}</p>
      </div>
      <Button
        data-home={hasMain ? "" : undefined}
        disabled={!hasMain}
        onClick={openNewTask}
        variant="default"
      >
        Give a task
      </Button>
    </div>
  );
}
