import { MenuAt, MenuItem, type Point } from "@nobs/ui-kit-web/menu";

import { intend, useSeen } from "../link/store";
import { startThread } from "../shell/keys";
import { goBack } from "../shell/places";
import type { SectionItem } from "./SectionRow";

type FolderMenuProps = { at: Point; item: SectionItem; onClose: () => void };

export function FolderMenu({ at, item: { name, folder, count }, onClose }: FolderMenuProps) {
  const folders = useSeen((seen) => seen.folders);
  const isFiltered = folders.some(({ isChosen }) => isChosen);
  const known = folders.find(({ path }) => path === folder);

  if (folder === null) {
    return null;
  }

  return (
    <MenuAt at={at} label={`Actions for “${name}”`} onClose={onClose} onGone={goBack}>
      <MenuItem onClick={() => startThread(folder)}>New thread</MenuItem>
      <MenuItem onClick={() => intend({ kind: "filter", folders: isFiltered ? [] : [folder] })}>
        {isFiltered ? "Show all folders" : "Show only this folder"}
      </MenuItem>
      <MenuItem
        disabled={!(known?.isRemovable ?? count === 0)}
        onClick={() => intend({ kind: "removeFolder", folder })}
      >
        Remove from sidebar
      </MenuItem>
    </MenuAt>
  );
}
