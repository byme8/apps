import type { Mark } from "./threads";

export type Place =
  { kind: "under"; thread: number } | { kind: "group"; group: number } | { kind: "folder" };

export type GroupStep = { kind: "up" } | { kind: "down" } | { kind: "at"; group: number };

export type NotesStep =
  | { kind: "typed"; put: number; text: string }
  | { kind: "save"; put: number; text: string }
  | { kind: "useTheirs" }
  | { kind: "keepMine" }
  | { kind: "leave" }
  | { kind: "keepEditing" }
  | { kind: "discard" };

export type Placed = {
  parent: number | null;
  group: number | null;
  below: number;
  isFolded: boolean;
  canSettle: boolean;
  asksToSettle: boolean;
  isSettled: boolean;
};

export type GroupItem = {
  group: number;
  name: string;
  count: number;
  isCollapsed: boolean;
  mark: Mark;
  hasNotes: boolean;
  isFirst: boolean;
  isLast: boolean;
};

export type GroupPlace = { group: number; name: string; takes: boolean };

export type Reach = {
  thread: number;
  under: Array<number>;
  groups: Array<GroupPlace>;
  folder: string | null;
};

export type Finding = { settled: number; isSettled: boolean; search: string };

export type Parent = { thread: number; title: string; section: string };

export type Theirs = { line: string; text: string };

export type NotesDialog = {
  number: number;
  group: number;
  name: string;
  text: string;
  put: number;
  theirs: Theirs | null;
  isGone: boolean;
  isLeaving: boolean;
  canSave: boolean;
};

export type Writer = { thread: number; title: string; isThere: boolean };
