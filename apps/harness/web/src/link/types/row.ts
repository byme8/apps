import type { Citation, Topic } from "./around";
import type { KeptImage } from "./compose";
import type { Writer } from "./together";

export type Entry = { key: number; row: Row };

export type Row =
  | {
      kind: "text";
      voice: Voice;
      text: string;
      images: Array<KeptImage>;
      from: Writer | null;
      cited: Array<Citation>;
      receipt?: Receipt;
      at?: number;
    }
  | { kind: "notes"; line: string; text: string }
  | { kind: "compaction"; line: string; summary: string | null }
  | { kind: "context"; line: string; topics: Array<Topic> }
  | {
      kind: "tool";
      tool: ToolKind;
      title: string;
      path: string | null;
      file: string | null;
      counts: Counts | null;
      outcome: Outcome;
      asks: Asks | null;
      thread: number | null;
      opens: string | null;
      images?: Array<KeptImage>;
      run?: WorkerRun;
    }
  | { kind: "plan"; steps: Array<Step> }
  | { kind: "page"; title: string; height: number; address: string | null; source: string | null };

export type Voice = "user" | "agent" | "thought" | "note" | "fork";

export type Receipt = "waiting" | "delivered";

export type ToolKind =
  | "read"
  | "edit"
  | "delete"
  | "move"
  | "search"
  | "execute"
  | "think"
  | "fetch"
  | "switchMode"
  | "question"
  | "lookUp"
  | "thread"
  | "other";

export type Outcome =
  "running" | "done" | "failed" | "declined" | "rejected" | "withdrawn" | "cancelled";

export type Asks = "permission" | "question";

export type Counts = { added: number; removed: number };

export type Step = { text: string; progress: StepProgress };

export type StepProgress = "pending" | "inProgress" | "completed";

export type Run = { first: number; last: number; text: string; tool: ToolKind };

export type Shape = { runs: Array<Run>; ends: Array<number> };

export type WorkerRun = {
  name: string;
  state: WorkerState;
  started: number | null;
  ms: number | null;
  progress: WorkerProgress | null;
  result: string | null;
  error: string | null;
  items: Array<WorkerItem>;
  leftOut: number;
  changes: WorkerChanges | null;
};

export type WorkerState = "asked" | "running" | "ok" | "failed" | "stopped" | "refused" | "lost";

export type WorkerProgress = { done: number; total: number; label: string | null };

export type WorkerItem =
  | {
      kind: "step";
      number: number;
      parent: number;
      name: string;
      started: number;
      progress: WorkerProgress | null;
      ended: WorkerStepEnd | null;
    }
  | {
      kind: "command";
      number: number;
      parent: number;
      text: string;
      started: number;
      line: string | null;
      ended: WorkerCommandEnd | null;
    }
  | { kind: "log"; parent: number; at: number; text: string }
  | { kind: "refusal"; parent: number; at: number; what: string; reason: string };

export type WorkerStepEnd = { ok: boolean; ms: number; error: string | null };

export type WorkerCommandEnd = { code: number; ms: number; characters: number };

export type WorkerChanges = { files: Array<WorkerFile>; leftOut: number; problem: string | null };

export type WorkerFile = {
  path: string;
  shown: string;
  what: WorkerFileFate;
  hasDiff: boolean;
  withheld: string | null;
};

export type WorkerFileFate = "changed" | "made" | "deleted";
