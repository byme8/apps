import type { Folder, Head } from "../link/types";

export type Offered = { path: string; name: string; isCurrent: boolean };

export type Start = { kind: "at"; folder: string } | { kind: "ask" } | { kind: "add" };

type Open = Pick<Head, "path" | "folder"> | null;

export function offeredFor(folders: Folder[], open: Open, isMoved: boolean): Offered[] {
  const all = folders.map(({ path, name }) => ({ path, name, isCurrent: false }));

  if (!open) {
    return all;
  }

  const name = all.find(({ path }) => path === open.path)?.name ?? open.folder;
  const others = all.filter(({ path }) => path !== open.path);

  return [{ path: open.path, name, isCurrent: isMoved }, ...others];
}

export function startFrom(folders: Folder[], open: Open): Start {
  const chosen = folders.filter(({ isChosen }) => isChosen);
  const offered = chosen.length > 0 ? chosen : folders;

  if (offered.length > 1) {
    return { kind: "ask" };
  }

  const folder = offered[0]?.path ?? open?.path;

  return folder === undefined ? { kind: "add" } : { kind: "at", folder };
}
