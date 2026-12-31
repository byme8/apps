import type { Placed, GroupItem, Parent, NotesDialog } from "./together";

export type ListEntry = { key: string; item: ListItem };

export type ListItem =
  | {
      kind: "section";
      name: string;
      tooltip: string | null;
      folder: string | null;
      count: number;
      isCollapsed: boolean;
      mark: Mark;
    }
  | ({ kind: "thread" } & ThreadItem)
  | ({ kind: "run" } & RunItem)
  | ({ kind: "group" } & GroupItem);

export type ThreadItem = {
  id: number;
  title: string;
  folder: string | null;
  agent: string;
  used: number;
  isDraft: boolean;
  mark: Mark;
  unavailable: string | null;
  hasSession: boolean;
  hasUnsent: boolean;
  asksBeforeRemoval: boolean;
  level: number;
  placed: Placed;
  groupName: string | null;
};

export type RunItem = {
  thread: number;
  id: string;
  name: string;
  about: string | null;
  mark: Mark;
  level: number;
};

export type Mark = "none" | "finished" | "working" | "held" | "failed" | "asking" | "waiting";

export type Head = {
  thread: number;
  title: string;
  folder: string;
  path: string;
  isDraft: boolean;
  hasSession: boolean;
  asksBeforeRemoval: boolean;
  unknownAgent: string | null;
  placed: Placed;
  place: string | null;
};

export type Folder = {
  path: string;
  name: string;
  isChosen: boolean;
  isRemovable: boolean;
  symbolsFrom: string | null;
};

export type Note = { text: string; isFailure: boolean; canHide: boolean };

export type Dialog =
  | {
      kind: "confirm";
      number: number;
      title: string;
      about: string | null;
      sentences: Array<string>;
      listed: Array<Listed>;
      confirm: string;
      onlyThis: string | null;
      isDestructive: boolean;
    }
  | {
      kind: "name";
      number: number;
      title: string;
      text: string;
      confirm: string;
      problem: string | null;
    }
  | { kind: "parents"; number: number; offered: Array<Parent> }
  | ({ kind: "notes" } & NotesDialog);

export type Listed = { title: string; folder: string; state: string | null };

export type ThreadTitle = { thread: number; title: string };
