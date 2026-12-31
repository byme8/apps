import type { ListItem } from "../../link/types";

export const THREAD = 36;
export const RUN = 28;
export const SETTLED = 52;
export const HEAD = 32;
export const EMPTY = 28;

const ABOVE_HEAD = 8;

type Items = ReadonlyMap<string, ListItem>;
type Among = { at: number; of: { count: number } };
type Size = { above: number; row: number; below: number };

export type Laid = {
  order: readonly string[];
  tops: readonly number[];
  bottoms: readonly number[];
  among: readonly Among[];
  height: number;
};

function sizeOf(item: ListItem | undefined, isFirst: boolean): Size {
  if (!item) {
    return { above: 0, row: 0, below: 0 };
  }

  if (item.kind === "run") {
    return { above: 0, row: RUN, below: 0 };
  }

  if (item.kind === "thread") {
    return { above: 0, row: item.placed.isSettled ? SETTLED : THREAD, below: 0 };
  }

  const isEmpty = !item.isCollapsed && item.count === 0;

  return { above: isFirst ? 0 : ABOVE_HEAD, row: HEAD, below: isEmpty ? EMPTY : 0 };
}

function levelOf(item: ListItem | undefined): number {
  if (item?.kind === "run") {
    return item.level + 1;
  }

  return item?.kind === "thread" && !item.placed.isSettled ? item.level + 1 : 0;
}

export function layoutOf(order: readonly string[], items: Items): Laid {
  const tops: number[] = [];
  const bottoms: number[] = [];
  const among: Among[] = [];
  const open: { count: number }[] = [];
  let height = 0;

  order.forEach((key, at) => {
    const item = items.get(key);
    const { above, row, below } = sizeOf(item, at === 0);
    const level = levelOf(item);
    const of = open[level] ?? { count: 0 };

    of.count += 1;
    open.length = level;
    open[level] = of;
    among.push({ at: of.count, of });
    tops.push(height + above);
    bottoms.push(height + above + row);
    height += above + row + below;
  });

  return { order, tops, bottoms, among, height };
}

export function drawnIn(
  { order, tops, bottoms }: Laid,
  [from, to]: readonly [number, number],
  always: readonly (string | null)[],
): number[] {
  return order.flatMap((key, at) => {
    const isNear = (bottoms[at] ?? 0) > from && (tops[at] ?? 0) < to;

    return isNear || always.includes(key) ? [at] : [];
  });
}
