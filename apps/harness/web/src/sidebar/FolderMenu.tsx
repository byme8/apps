import { MenuAt, MenuItem, type Point } from "@nobs/ui-kit-web/menu";
import { CheckIcon } from "lucide-react";

import { intend, useSeen } from "../link/store";
import { startThread } from "../shell/keys";
import { goBack } from "../shell/places";
import type { SectionItem } from "./SectionRow";

type FolderMenuProps = { at: Point; item: SectionItem; onClose: () => void };

function SymbolsItem({ folder }: { folder: string }) {
  const folders = useSeen((seen) => seen.folders);
  const from = folders.find(({ path }) => path === folder)?.symbolsFrom ?? null;
  const above = from === folder ? null : from;
  const isOn = from !== null;
  const name = folders.find(({ path }) => path === above)?.name ?? above;

  return (
    <MenuItem
      aria-checked={isOn}
      disabled={above !== null}
      onClick={() => intend({ kind: "folder", folder, act: { kind: "symbols", isOn: !isOn } })}
      role="menuitemcheckbox"
    >
      Symbol tools
      {name !== null && <span className="min-w-0 max-w-48 truncate">from {name}</span>}
      {isOn && <CheckIcon aria-hidden className="ms-auto" />}
    </MenuItem>
  );
}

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
      <SymbolsItem folder={folder} />
      <MenuItem
        disabled={!(known?.isRemovable ?? count === 0)}
        onClick={() => intend({ kind: "folder", folder, act: { kind: "remove" } })}
      >
        Remove from sidebar
      </MenuItem>
    </MenuAt>
  );
}
