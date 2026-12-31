import type { ListItem, RunItem, Scope } from "../../link/types";

type Items = ReadonlyMap<string, ListItem>;

const RUN = "s:";

export function keyOfRun({ thread, id }: Pick<RunItem, "thread" | "id">): string {
  return `${RUN}${String(thread)}:${id}`;
}

export function isRun(key: string): boolean {
  return key.startsWith(RUN);
}

export function openRunIn(scope: Scope | null, items: Items): string | null {
  if (!scope || scope.subAgent === null) {
    return null;
  }

  const key = keyOfRun({ thread: scope.thread, id: scope.subAgent });

  return items.has(key) ? key : null;
}
