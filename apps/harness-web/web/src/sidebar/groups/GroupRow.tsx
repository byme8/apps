import type { GroupItem } from "../../link/types";
import { startAt } from "../acts";
import type { Among } from "../row";
import { HeadRow } from "../SectionRow";

type GroupRowProps = Among & { id: string; isCurrent: boolean; item: GroupItem };

export function GroupRow({ item, ...row }: GroupRowProps) {
  const { group, name, count, isCollapsed, mark } = item;

  return (
    <HeadRow
      head={{ name, tip: name, count, isCollapsed, mark }}
      onNew={() => startAt({ kind: "newIn", group })}
      {...row}
    />
  );
}
