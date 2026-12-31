import { isRun } from "../runs/key";

type Order = readonly string[];
type Kept = { before: number; after: number };
type Home = { section: string | null; at: number };

export type Seen = { top: number; offsets: readonly number[] };
export type Held = { key: string; offset: number };

function homesOf(order: Order): Map<string, Home> {
  const homes = new Map<string, Home>();
  let section: string | null = null;

  order.forEach((key, at) => {
    if (key.startsWith("t:") || isRun(key)) {
      homes.set(key, { section, at });
    } else {
      section = key;
    }
  });

  return homes;
}

function longestInOrder(kept: readonly Kept[]): Kept[] {
  const ends: number[] = [];
  const previous: number[] = [];

  kept.forEach(({ after }, at) => {
    const found = ends.findIndex((end) => (kept[end]?.after ?? 0) >= after);
    const length = found < 0 ? ends.length : found;

    previous.push(ends[length - 1] ?? -1);
    ends[length] = at;
  });

  const longest: Kept[] = [];

  for (let at = ends.at(-1) ?? -1; at >= 0; at = previous[at] ?? -1) {
    longest.unshift(...kept.slice(at, at + 1));
  }

  return longest;
}

export function firstKept(before: Order, after: Order, top: number): Kept | undefined {
  const first = before[top];

  if (first === undefined || !after.includes(first)) {
    return undefined;
  }

  const homes = homesOf(after);

  const kept = [...homesOf(before)].flatMap(([key, { section, at }]) => {
    const now = homes.get(key);

    return now?.section === section ? [{ before: at, after: now.at }] : [];
  });

  return longestInOrder(kept).find((row) => row.before >= top);
}

function sameFrom(before: Order, after: Order, from: "start" | "end"): number {
  const most = Math.min(before.length, after.length);

  const isSame = (at: number): boolean => {
    return from === "start" ? before[at] === after[at] : before.at(-1 - at) === after.at(-1 - at);
  };

  let same = 0;

  while (same < most && isSame(same)) {
    same += 1;
  }

  return same;
}

export function heldRow(before: Order, after: Order, { top, offsets }: Seen): Held | undefined {
  const start = sameFrom(before, after, "start");
  const left = Math.min(before.length, after.length) - start;
  const end = Math.min(sameFrom(before, after, "end"), left);
  const first = before[top];

  if (first === undefined) {
    return undefined;
  }

  if (top < start || top >= before.length - end) {
    return { key: first, offset: offsets[top] ?? 0 };
  }

  const kept = firstKept(before, after, top);

  if (kept) {
    return { key: before[kept.before] ?? first, offset: offsets[kept.before] ?? 0 };
  }

  const isAsLong = before.length === after.length;
  const key = after[isAsLong ? top : Math.min(top, after.length - end)];

  return key === undefined ? undefined : { key, offset: isAsLong ? (offsets[top] ?? 0) : 0 };
}
