import type { GroupItem } from "../../link/types";
import { startAt } from "../acts";
import { HeadRow } from "../SectionRow";

type GroupRowProps = { id: string; isCurrent: boolean; item: GroupItem };

export function GroupRow({ id, isCurrent, item }: GroupRowProps) {
  const { group, name, count, isCollapsed, mark } = item;

  return (
    <HeadRow
      head={{ name, tip: name, count, isCollapsed, mark }}
      id={id}
      isCurrent={isCurrent}
      onNew={() => startAt({ kind: "newIn", group })}
    />
  );
}
