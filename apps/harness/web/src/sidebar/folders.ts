import { intend } from "../link/store";
import type { Folder } from "../link/types";
import { addFolder } from "../shell/keys";

export const ALL = "all";
export const ADD = "add";
export const PATH = "p:";

export function labelOf(folders: Folder[]): string {
  const names = folders.filter(({ isChosen }) => isChosen).map(({ name }) => name);

  return names.length > 0 ? `Folders: ${names.join(", ")}` : "Filter by folder";
}

export function toggled(folders: Folder[], path: string): string[] {
  const chosen = folders.filter(({ isChosen }) => isChosen).map((folder) => folder.path);

  return chosen.includes(path) ? chosen.filter((one) => one !== path) : [...chosen, path];
}

export function found(folders: Folder[], query: string): string[] {
  const words = query.trim().toLowerCase();
  const paths = folders.map(({ path }) => path);

  if (words === "") {
    return [ALL, ...paths.map((path) => PATH + path), ADD];
  }

  return paths.filter((path) => path.toLowerCase().includes(words)).map((path) => PATH + path);
}

export function choose(value: string): void {
  if (value === ADD) {
    addFolder();
  } else {
    const folders = value === ALL ? [] : [value.slice(PATH.length)];

    intend({ kind: "filter", folders });
  }
}

export function addTo(folders: Folder[], value: string | null): boolean {
  const isFolder = value?.startsWith(PATH) ?? false;

  if (value && isFolder) {
    intend({ kind: "filter", folders: toggled(folders, value.slice(PATH.length)) });
  }

  return isFolder;
}
