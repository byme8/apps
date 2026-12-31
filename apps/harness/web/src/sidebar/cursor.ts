import { create } from "zustand";

import type { Seen } from "../link/apply";
import { useSeen } from "../link/store";
import type { ListItem } from "../link/types";
import { isRun, openRunIn } from "./runs/key";

type Order = readonly string[];
type Items = ReadonlyMap<string, ListItem>;
type Listed = Pick<Seen, "listOrder" | "listItems" | "scope">;
type Cursor = { spot: string | null; isQuiet: boolean };

export const useCursor = create<Cursor>()(() => ({ spot: null, isQuiet: false }));

let above: string[] = [];

export function keyOfThread(thread: number): string {
  return `t:${String(thread)}`;
}

export function isThread(key: string): boolean {
  return key.startsWith("t:");
}

export function sectionOf(order: Order, key: string): string | null {
  const before = order.slice(0, order.indexOf(key) + 1);

  return before.findLast((one) => !isThread(one) && !isRun(one)) ?? null;
}

function levelOf(items: Items, key: string): number {
  const item = items.get(key);

  return item?.kind === "thread" || item?.kind === "run" ? item.level : -1;
}

export function parentOf(order: Order, items: Items, key: string): string | null {
  const level = levelOf(items, key);
  const before = order.slice(0, Math.max(order.indexOf(key), 0));

  return before.findLast((one) => levelOf(items, one) < level) ?? null;
}

function allAbove(order: Order, items: Items, key: string): string[] {
  const parent = parentOf(order, items, key);

  return parent === null ? [] : [parent, ...allAbove(order, items, parent)];
}

export function stepped(order: Order, from: string | null, by: number): string | null {
  const at = from === null ? -1 : order.indexOf(from);
  const next = at < 0 ? 0 : Math.min(Math.max(at + by, 0), order.length - 1);

  return order[next] ?? null;
}

export function nearest(before: Order, now: Order, spot: string): string | null {
  const section = sectionOf(before, spot);
  const at = section === null ? -1 : now.indexOf(section);
  const below = now[at + 1];

  if (isThread(spot) && at >= 0 && (below === undefined || !isThread(below))) {
    return section;
  }

  return now[Math.min(before.indexOf(spot), now.length - 1)] ?? null;
}

export function hiding(items: Items, parents: Order): string | null {
  const shown = parents.find((key) => items.has(key));
  const item = shown === undefined ? undefined : items.get(shown);

  if (!item || item.kind === "run") {
    return null;
  }

  const isClosed = item.kind === "thread" ? item.placed.isFolded : item.isCollapsed;

  return isClosed ? (shown ?? null) : null;
}

function threadOfEnded(items: Items, spot: string, parents: Order): string | null {
  const thread = isRun(spot) ? parents[0] : undefined;

  return thread !== undefined && items.has(thread) ? thread : null;
}

export function currentOf({ listOrder, listItems, scope }: Listed, spot: string | null) {
  const open = openRunIn(scope, listItems) ?? (scope && keyOfThread(scope.thread));
  const shown = [spot, open].find((key) => key !== null && listItems.has(key));

  return shown ?? listOrder[0] ?? null;
}

export function setSpot(spot: string | null, isQuiet = false): void {
  const { listOrder, listItems } = useSeen.getState();

  above = spot === null ? [] : allAbove(listOrder, listItems, spot);
  useCursor.setState({ spot, isQuiet });
}

export function keepSpot({ listOrder, listItems }: Seen, before: Order): void {
  const { spot } = useCursor.getState();

  if (spot === null) {
    return;
  }

  if (listItems.has(spot)) {
    above = allAbove(listOrder, listItems, spot);
  } else {
    const left = threadOfEnded(listItems, spot, above) ?? hiding(listItems, above);

    setSpot(left ?? nearest(before, listOrder, spot), true);
  }
}
