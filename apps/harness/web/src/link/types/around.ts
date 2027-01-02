import type { Scope } from "./intent";
import type { Asks } from "./row";

export type View =
  | { kind: "waiting"; text: string }
  | { kind: "document"; address: string; note: string | null }
  | { kind: "site"; url: string; address: string }
  | { kind: "refused"; text: string; url: string | null };

export type Large = {
  number: number;
  thread: number;
  title: string;
  path: string | null;
  view: View;
};

export type RunState = "working" | "done" | "failed" | "stopped" | "ended";

export type SubAgent = {
  id: string;
  name: string;
  about: string | null;
  state: RunState;
  started: number;
  ended: number | null;
  context: number | null;
  doing: string | null;
};

export type WorkKind = "command" | "monitor" | "worker" | "process";

export type Work = {
  id: string;
  kind: WorkKind;
  name: string;
  command: string | null;
  agent: string | null;
  state: RunState;
  started: number;
  ended: number | null;
  until: number | null;
  isStopping: boolean;
};

export type StartedBy = { thread: number | null; title: string };

export type NotesOf = { group: number; name: string; hasNotes: boolean };

export type Web = { site: string; url: string; isGithub: boolean };

export type Repo = {
  branch: string;
  files: number;
  added: number;
  removed: number;
  opensGit: boolean;
  web: Web | null;
};

export type Usage = { used: number; size: number; compactsAt: number | null };

export type PinKind = "page" | "note";

export type PinnedItem = { kind: PinKind; name: string; updated: number; entry: number | null };

export type Details = {
  agent: string;
  path: string;
  startedBy: StartedBy | null;
  notes: NotesOf | null;
  isSettled: boolean;
  hasSymbols: boolean;
  pins: Array<PinnedItem>;
  repo: Repo | null;
  usage: Usage | null;
  subAgents: Array<SubAgent>;
  background: Array<Work>;
};

export type RunFoot = { hasReported: boolean; asks: Asks | null; request: number | null };

export type LineSide = "old" | "new";

export type Cited =
  | { kind: "reply"; text: string }
  | { kind: "lines"; path: string; side: LineSide; first: number; last: number; text: string };

export type Citing = { thread: number; entry: number; what: Cited; comment: string };

export type Citation = {
  id: number;
  source: string;
  isCode: boolean;
  quote: string;
  comment: string;
};

export type Got = "whole" | "text" | "mention" | "counted";

export type Topic = { title: string; entries: string; isOne: boolean; got: Got; text: string };

export type SidePanel = {
  thread: number;
  step: number;
  canGoBack: boolean;
  canGoForward: boolean;
  shown: SideShown;
  view: SideView;
};

export type SidePanelAct =
  | { kind: "showFile"; path: string }
  | { kind: "showContext"; scope: Scope; entry: number }
  | { kind: "showPage"; name: string }
  | { kind: "showNote"; name: string }
  | { kind: "pinPage"; entry: number }
  | { kind: "pinNote"; entry: number; name: string }
  | { kind: "unpin"; name: string; entry: number | null }
  | { kind: "back" }
  | { kind: "forward" }
  | { kind: "close" };

export type SideShown =
  | { kind: "context"; scope: Scope; entry: number; line: string }
  | { kind: "file"; path: string; parts: Array<string> }
  | { kind: "page"; name: string; entry: number | null; path: string | null }
  | { kind: "note"; name: string; entry: number | null; isPinned: boolean };

export type SideView =
  | { kind: "waiting"; text: string }
  | { kind: "text"; notes: Array<string> }
  | { kind: "document"; address: string; note: string | null }
  | { kind: "refused"; text: string };
