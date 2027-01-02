import { Toggle } from "@nobs/ui-kit-web/toggle";
import { ToggleGroup } from "@nobs/ui-kit-web/toggle-group";
import { useId } from "react";

import { useSeen } from "../../link/store";
import type { BoardBy } from "../../link/types";
import { groupBy } from "../acts";

const CHOICES: { by: BoardBy; name: string }[] = [
  { by: "none", name: "None" },
  { by: "project", name: "Project" },
  { by: "group", name: "Group" },
];

export function GroupBy() {
  const by = useSeen(({ boardLanes }) => boardLanes.by);
  const label = useId();

  const pick = ([wanted]: BoardBy[]): void => {
    if (wanted) {
      groupBy(wanted);
    }
  };

  return (
    <div className="flex shrink-0 items-center gap-2 px-3 pb-2">
      <span className="text-muted-foreground text-small" id={label}>
        Group by
      </span>
      <ToggleGroup<BoardBy> aria-labelledby={label} onValueChange={pick} value={[by]}>
        {CHOICES.map(({ by: choice, name }) => (
          <Toggle<BoardBy> key={choice} value={choice}>
            {name}
          </Toggle>
        ))}
      </ToggleGroup>
    </div>
  );
}
