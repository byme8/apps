import { resolve } from "node:path";

import type { Ask } from "../../protocol";
import { sourcesOf } from "../../workers/files/sources";

type Place = { ask: Ask; session: string; folder: string; id: string };
type Hit = { path: string; address: string; isAway: boolean };

export const UNCHECKED_FILE =
  "Nothing was done: Harness could not check whether this is an indexed source file.";

export function useEdit(tool: string, address: string): string {
  return (
    `${address} is an indexed source file, and ${tool} is closed to those. Use edit with the ` +
    `address and mark that read gives for ${address}#<name>. It changes, inserts and deletes ` +
    "symbols."
  );
}

export function useCopy(tool: string, path: string): string {
  return (
    `${path} is an indexed source file of the folder this session works in, and ${tool} is ` +
    "closed to those. You work in a folder of your own: use the copy there, with outline, " +
    "read and edit and with paths from its root."
  );
}

export async function indexedAmong(
  { ask, session, folder, id }: Place,
  paths: string[],
): Promise<Hit | undefined> {
  const indexedFrom = async (from: string, given: string[]) => {
    const found = await sourcesOf(ask, from, id).indexed(given);

    return found.find(({ inside }) => inside === 0);
  };

  const own = await indexedFrom(folder, paths);

  if (own) {
    return { path: paths[own.at] ?? "", address: own.address, isAway: false };
  }

  if (resolve(folder) === resolve(session)) {
    return undefined;
  }

  const away = await indexedFrom(
    session,
    paths.map((path) => resolve(folder, path)),
  );

  return away && { path: paths[away.at] ?? "", address: away.address, isAway: true };
}
