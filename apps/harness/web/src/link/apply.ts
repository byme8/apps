import { type ListChange, listChanged } from "./applyList";
import { NO_PARTS, type PartChange, type Parts, partChanged } from "./applyParts";
import type {
  Appearance,
  Batch,
  Body,
  Change,
  Composed,
  DeviceQuestion,
  Dialog,
  Folder,
  Head,
  ListItem,
  Note,
  Row,
  Scope,
  Shape,
  Standing,
} from "./types";

export type Seen = Parts & {
  number: number;
  isWaiting: boolean;
  appearance: Appearance;
  sidebarWidth: number;
  folders: Folder[];
  isListed: boolean;
  listOrder: readonly string[];
  listItems: Map<string, ListItem>;
  titles: ReadonlyMap<number, string>;
  note: Note | null;
  dialog: Dialog | null;
  device: DeviceQuestion | null;
  head: Head | null;
  standing: Standing;
  composed: Composed;
  scope: Scope | null;
  order: readonly number[];
  rows: Map<number, Row>;
  shape: Shape;
  bodies: Map<number, Body>;
};

type ThreadChange = Exclude<Change, ListChange | PartChange>;

const NO_SHAPE: Shape = { runs: [], ends: [] };

export const NOTHING: Seen = {
  ...NO_PARTS,
  number: 0,
  isWaiting: true,
  appearance: "system",
  sidebarWidth: 256,
  folders: [],
  isListed: false,
  listOrder: [],
  listItems: new Map(),
  titles: new Map(),
  note: null,
  dialog: null,
  device: null,
  head: null,
  standing: {
    agent: "",
    folder: "",
    phase: "loading",
    inTurn: false,
    status: null,
    activity: null,
    preparing: null,
    trouble: null,
    requests: [],
  },
  composed: { number: 0, text: "", given: [] },
  scope: null,
  order: [],
  rows: new Map(),
  shape: NO_SHAPE,
  bodies: new Map(),
};

export function keepOnly<Key>(kept: Iterable<Key>, ...maps: Map<Key, unknown>[]): void {
  const keys = new Set(kept);

  for (const map of maps) {
    for (const key of map.keys()) {
      if (!keys.has(key)) {
        map.delete(key);
      }
    }
  }
}

function grown(row: Row | undefined, more: string): Row | undefined {
  return row?.kind === "text" ? { ...row, text: row.text + more } : row;
}

function pictured({ scope, entries }: Extract<Change, { kind: "picture" }>): Partial<Seen> {
  const rows = new Map(entries.map(({ key, row }) => [key, row]));

  return { scope, rows, order: [...rows.keys()], shape: NO_SHAPE, bodies: new Map() };
}

function inRow(seen: Seen, key: number, row: Row | undefined): Partial<Seen> {
  if (row) {
    seen.rows.set(key, row);
  }

  return {};
}

function threadChanged(seen: Seen, what: ThreadChange): Partial<Seen> {
  switch (what.kind) {
    case "head":
      return { head: what.head };
    case "standing":
      return { standing: what.standing };
    case "composed":
      return { composed: what.composed };
    case "picture":
      return pictured(what);
    case "entry":
      return inRow(seen, what.entry.key, what.entry.row);
    case "grew":
      return inRow(seen, what.key, grown(seen.rows.get(what.key), what.text));
    case "order":
      keepOnly(what.keys, seen.rows, seen.bodies);

      return { order: what.keys };
    case "shape":
      return { shape: what.shape };
    case "device":
      return { device: what.question };
    case "body":
      seen.bodies.set(what.key, what.body);

      return {};
    case "flush":
    case "settings":
    case "console":
      return {};
  }
}

function changed(seen: Seen, what: Change): Partial<Seen> {
  switch (what.kind) {
    case "appearance":
    case "sidebar":
    case "folders":
    case "list":
    case "listItem":
    case "listOrder":
    case "titles":
    case "note":
    case "dialog":
      return listChanged(seen, what);
    case "finding":
    case "reach":
    case "apparatus":
    case "board":
    case "boardLanes":
    case "boardHere":
    case "boardGoing":
    case "leading":
    case "large":
    case "limits":
    case "sidePanel":
    case "sidePanelText":
    case "details":
    case "run":
    case "citations":
    case "messageBox":
    case "options":
    case "commands":
    case "foundFiles":
    case "drag":
    case "newTask":
    case "terminal":
      return partChanged(what);
    default:
      return threadChanged(seen, what);
  }
}

export function hasGap({ number, isWaiting }: Seen, batch: Batch): boolean {
  return !batch.whole && (isWaiting || batch.number !== number + 1);
}

export function applied(seen: Seen, { number, changes }: Batch): Seen {
  const changesList = changes.some(({ kind }) => kind === "listItem" || kind === "listOrder");
  const listItems = changesList ? new Map(seen.listItems) : seen.listItems;
  let now = { ...seen, listItems, number, isWaiting: false };

  for (const what of changes) {
    now = { ...now, ...changed(now, what) };
  }

  return now;
}
