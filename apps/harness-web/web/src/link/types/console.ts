import type { StepProgress } from "./row";

export type ConsoleAct =
  | { kind: "play"; thread: number; scenario: string; speed: Speed; hold: number | null }
  | { kind: "say"; thread: number; text: string; speed: Speed }
  | { kind: "use"; thread: number; form: number; filled: Filled; speed: Speed }
  | {
      kind: "finish";
      thread: number;
      tool: string;
      hasFailed: boolean;
      output: string;
      speed: Speed;
    }
  | { kind: "takeBack"; thread: number; request: string; speed: Speed }
  | { kind: "end"; thread: number; how: Ending; speed: Speed }
  | { kind: "control"; thread: number; control: Control }
  | { kind: "save"; thread: number; form: number; name: string; about: string };

export type Ending =
  | "endTurn"
  | "tokenLimit"
  | "tooManyTurns"
  | "refusal"
  | "signIn"
  | "agentError"
  | "crash"
  | "serverExit";

export type Kind =
  | "think"
  | "read"
  | "edit"
  | "create"
  | "command"
  | "search"
  | "fetch"
  | "other"
  | "question"
  | "plan"
  | "page"
  | "blockedPage"
  | "pageFile"
  | "changeSource";

export type AskedQuestion = { header: string; text: string; choices: string; isMultiple: boolean };

export type PlannedStep = { text: string; progress: StepProgress };

export type Filled = {
  kind: Kind;
  texts: Array<string>;
  asks: boolean;
  finish: Finish;
  questions: Array<AskedQuestion>;
  steps: Array<PlannedStep>;
};

export type FormField = { label: string; text: string; isLong: boolean };

export type KindForm = {
  kind: Kind;
  label: string;
  fields: Array<FormField>;
  asks: boolean | null;
  hasFinish: boolean;
};

export type ScenarioRow = { name: string; about: string; group: Group; tryThis: string | null };

export type Whys = {
  act: string | null;
  play: string | null;
  end: string | null;
  takeBack: string | null;
  save: string | null;
};

export type RunningTool = { id: string; title: string; output: string };

export type OpenAsk = { id: string; title: string; asked: string };

export type ConsoleState = {
  thread: number | null;
  threadLine: string | null;
  line: string;
  next: string;
  answer: string | null;
  refused: string | null;
  hint: string;
  isPlaying: boolean;
  isPaused: boolean;
  why: Whys;
  tools: Array<RunningTool>;
  requests: Array<OpenAsk>;
};

export type LogCitation = { from: string; quote: string; comment: string };

export type LogEntry = {
  number: number;
  at: number;
  line: string;
  citations: Array<LogCitation>;
  text: string;
  images: number;
};

export type ConsoleChange =
  | { kind: "kinds"; kinds: Array<KindForm> }
  | { kind: "scenarios"; list: Array<ScenarioRow> }
  | { kind: "state"; state: ConsoleState }
  | { kind: "log"; thread: number | null; entries: Array<LogEntry> }
  | { kind: "logged"; entries: Array<LogEntry> }
  | { kind: "used"; form: number; problem: string | null };

export type Speed = "slow" | "real" | "fast";

export type Control = "next" | "continue" | "takeOver";

export type Finish = "completed" | "failed" | "later";

export type Group = "replies" | "tools" | "requests" | "failures" | "threads" | "saved";
