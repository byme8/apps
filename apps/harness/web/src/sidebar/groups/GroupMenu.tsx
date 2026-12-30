import { MenuAt, MenuItem, type Point } from "@nobs/ui-kit-web/menu";

import { intend } from "../../link/store";
import type { GroupItem } from "../../link/types";
import { goBack } from "../../shell/places";
import { moveGroup, startAt } from "../acts";

type GroupMenuProps = { at: Point; item: GroupItem; onClose: () => void };

export function GroupMenu({ at, item, onClose }: GroupMenuProps) {
  const { group, name, hasNotes, isFirst, isLast } = item;

  return (
    <MenuAt at={at} label={`Actions for “${name}”`} onClose={onClose} onGone={goBack}>
      <MenuItem onClick={() => startAt({ kind: "newIn", group })}>New thread</MenuItem>
      <MenuItem onClick={() => intend({ kind: "renameGroup", group })}>Rename…</MenuItem>
      <MenuItem onClick={() => intend({ kind: "openNotes", group })}>Notes…</MenuItem>
      <MenuItem disabled={isFirst} onClick={() => moveGroup(group, { kind: "up" })}>
        Move up
      </MenuItem>
      <MenuItem disabled={isLast} onClick={() => moveGroup(group, { kind: "down" })}>
        Move down
      </MenuItem>
      <MenuItem isDestructive onClick={() => intend({ kind: "deleteGroup", group })}>
        {hasNotes ? "Delete…" : "Delete"}
      </MenuItem>
    </MenuAt>
  );
}
