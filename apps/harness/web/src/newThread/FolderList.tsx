import { type FilterItem, FilterList } from "@nobs/ui-kit-web/filter-list";
import { FolderIcon, FolderPlusIcon } from "lucide-react";

import type { Offered } from "./folders";

const ADD = "add";
const PATH = "p:";

function itemsOf(offered: Offered[]): FilterItem[] {
  const folders = offered.map(({ path, name, isCurrent }): FilterItem => {
    const icon = <FolderIcon aria-hidden />;

    return { value: PATH + path, name, icon, sought: path, isChosen: isCurrent };
  });

  const icon = <FolderPlusIcon aria-hidden />;

  return [...folders, { value: ADD, name: "Add folder…", icon, sought: null, isChosen: false }];
}

type FolderListProps = {
  hint: string;
  offered: Offered[];
  onPick: (folder: string | null) => void;
};

export function FolderList({ hint, offered, onPick }: FolderListProps) {
  return (
    <FilterList
      hint={hint}
      items={itemsOf(offered)}
      onPick={(value) => onPick(value === ADD ? null : value.slice(PATH.length))}
    />
  );
}
