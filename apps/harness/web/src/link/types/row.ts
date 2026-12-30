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
