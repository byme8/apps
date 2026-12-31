import { keepOnly, type Seen } from "./apply";
import type { Change } from "./types";

type ListKind =
  | "appearance"
  | "sidebar"
  | "folders"
  | "list"
  | "listItem"
  | "listOrder"
  | "titles"
  | "note"
  | "dialog";

export type ListChange = Extract<Change, { kind: ListKind }>;

export function listChanged(seen: Seen, what: ListChange): Partial<Seen> {
  switch (what.kind) {
    case "appearance":
      return { appearance: what.appearance };
    case "sidebar":
      return { sidebarWidth: what.width };
    case "folders":
      return { folders: what.folders };
    case "list": {
      const listItems = new Map(what.items.map(({ key, item }) => [key, item]));

      return { isListed: what.isListed, listItems, listOrder: [...listItems.keys()] };
    }
    case "listItem":
      seen.listItems.set(what.entry.key, what.entry.item);

      return {};
    case "listOrder":
      keepOnly(what.keys, seen.listItems);

      return { listOrder: what.keys };
    case "titles":
      return { titles: new Map(what.titles.map(({ thread, title }) => [thread, title])) };
    case "note":
      return { note: what.note };
    case "dialog":
      return { dialog: what.dialog };
  }
}
