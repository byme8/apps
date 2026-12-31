import type { ListItem, Place, Reach } from "../../link/types";

export type Landing =
  | { kind: "rest" }
  | { kind: "takes"; place: Place }
  | { kind: "reorders"; isAbove: boolean }
  | { kind: "refuses" };

type Around = { reach: Reach | null; order: readonly string[] };
type Placed = { item: ListItem | undefined; key: string };

const REST: Landing = { kind: "rest" };
const REFUSES: Landing = { kind: "refuses" };

function takes(place: Place, isTaken: boolean): Landing {
  return isTaken ? { kind: "takes", place } : REFUSES;
}

function ofThread(thread: number, over: ListItem, reach: Reach | null): Landing {
  if (reach?.thread !== thread) {
    return REST;
  }

  switch (over.kind) {
    case "thread":
      return takes({ kind: "under", thread: over.id }, reach.under.includes(over.id));
    case "group": {
      const place = reach.groups.find(({ group }) => group === over.group);

      return takes({ kind: "group", group: over.group }, place?.takes ?? false);
    }
    case "run":
      return REST;
    case "section":
      return takes({ kind: "folder" }, over.folder !== null && reach.folder === over.folder);
  }
}

export function landingOf(dragged: Placed, over: Placed, { reach, order }: Around): Landing {
  if (!dragged.item || !over.item) {
    return REST;
  }

  if (dragged.item.kind === "thread") {
    return ofThread(dragged.item.id, over.item, reach);
  }

  if (over.item.kind !== "group") {
    return REFUSES;
  }

  const isSame = dragged.key === over.key;
  const isAbove = order.indexOf(over.key) < order.indexOf(dragged.key);

  return isSame ? REST : { kind: "reorders", isAbove };
}

export function lookOfLanding(landing: Landing, isOver: boolean): string {
  if (landing.kind === "refuses") {
    return "opacity-40";
  }

  if (!isOver || landing.kind === "rest") {
    return "";
  }

  if (landing.kind === "takes") {
    return "ring-2 ring-primary ring-inset";
  }

  const bar = "after:absolute after:inset-x-0 after:h-0.5 after:rounded-full after:bg-primary";

  return `${bar} ${landing.isAbove ? "after:top-0" : "after:bottom-0"}`;
}
