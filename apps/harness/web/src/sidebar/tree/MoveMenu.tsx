import { MenuItem, MenuSeparator } from "@nobs/ui-kit-web/menu";
import { Submenu } from "@nobs/ui-kit-web/submenu";
import { CheckIcon } from "lucide-react";
import { useEffect } from "react";

import { intend, useSeen } from "../../link/store";
import type { GroupPlace, Placed, Reach } from "../../link/types";
import { move } from "../acts";
import { RefusedItem } from "./RefusedItem";

const NO_PARENT = "There is no thread it can go under.";

type MoveMenuProps = { thread: number; placed: Placed };

function useReach(thread: number): Reach | null {
  const reach = useSeen((seen) => seen.reach);

  useEffect(() => {
    intend({ kind: "weigh", thread });

    return () => intend({ kind: "weigh", thread: null });
  }, [thread]);

  return reach?.thread === thread ? reach : null;
}

type GroupProps = MoveMenuProps & { place: GroupPlace };

function Group({ thread, placed, place: { group, name } }: GroupProps) {
  const isThere = placed.group === group && placed.parent === null;

  return (
    <MenuItem
      aria-checked={isThere}
      onClick={() => {
        if (!isThere) {
          move(thread, { kind: "group", group });
        }
      }}
      role="menuitemcheckbox"
    >
      <span className="min-w-0 max-w-64 truncate">{name}</span>
      {isThere && <CheckIcon aria-hidden className="ms-auto" />}
    </MenuItem>
  );
}

function Places({ thread, placed, groups }: MoveMenuProps & { groups: GroupPlace[] }) {
  const { group, parent } = placed;
  const top = group === null ? ({ kind: "folder" } as const) : ({ kind: "group", group } as const);

  return (
    <>
      {groups.map((place) => (
        <Group key={place.group} place={place} placed={placed} thread={thread} />
      ))}
      {groups.length > 0 && <MenuSeparator />}
      <MenuItem onClick={() => intend({ kind: "newGroup", with: thread })}>New group…</MenuItem>
      {group !== null && (
        <MenuItem onClick={() => move(thread, { kind: "folder" })}>Folder group</MenuItem>
      )}
      {parent !== null && <MenuItem onClick={() => move(thread, top)}>Top level</MenuItem>}
    </>
  );
}

export function MoveMenu({ thread, placed }: MoveMenuProps) {
  const reach = useReach(thread);

  return (
    <>
      <Submenu label="Move to">
        <Places groups={reach?.groups ?? []} placed={placed} thread={thread} />
      </Submenu>
      {reach?.under.length === 0 ? (
        <RefusedItem why={NO_PARENT}>Move under…</RefusedItem>
      ) : (
        <MenuItem onClick={() => intend({ kind: "askParent", thread })}>Move under…</MenuItem>
      )}
    </>
  );
}
