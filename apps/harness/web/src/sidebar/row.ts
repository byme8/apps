import type { Mark, ThreadItem } from "../link/types";
import { openThread } from "./acts";

export const ROW = [
  "group/row relative flex w-full cursor-pointer items-center gap-2.5 rounded-md",
  "text-left text-sm outline-none focus-visible:ring-2 focus-visible:ring-inset",
  "focus-visible:ring-ring",
].join(" ");

const OPEN = [
  "bg-popover font-medium text-foreground not-dark:not-focus-visible:ring-1",
  "not-dark:not-focus-visible:ring-border not-dark:not-focus-visible:ring-inset dark:bg-accent",
].join(" ");

const FOUND = "bg-accent font-medium text-foreground ring-2 ring-ring ring-inset";
const QUIET = "text-foreground/75 hover:bg-[var(--control-hover)] hover:text-foreground";
const LIT = "font-medium text-foreground hover:bg-[var(--control-hover)]";

export type Among = { at: number; count: number };

export function amongOf({ at, count }: Among) {
  return { "aria-posinset": at, "aria-setsize": count };
}

type Look = { isOpen: boolean; isFound: boolean; mark: Mark };

export function lookOf({ isOpen, isFound, mark }: Look): string {
  if (isFound) {
    return FOUND;
  }

  if (isOpen) {
    return OPEN;
  }

  return mark === "none" ? QUIET : LIT;
}

export function press(item: ThreadItem, clicks: number): void {
  if (clicks < 3) {
    openThread(item, clicks === 2 ? "enter" : "click");
  }
}
