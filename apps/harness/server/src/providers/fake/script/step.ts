import type {
  AgentCommand,
  Called,
  HarnessCall,
  LookUp,
  PlanStep,
  Question,
  ToolContent,
  ToolInput,
  ToolKind,
  Update,
} from "../../../protocol";
import type { SymbolCall } from "../../../symbols";
import type { Happening } from "../../../workers/types";
import type { Sink } from "../../provider";
import type { SubAgentList } from "../../sub-agents";
import type { Shells } from "../shells/shells";
import type { SmallWay } from "../environment";
import type { Act } from "./act";

export type Ending = Extract<Update, { event: "turnEnded" }> | Extract<Update, { event: "failed" }>;

export type RunGroup = { after: number; events: Happening[] };
export type GoingOn = { after: number; said: string; report: string };

export type FakeRun = {
  id: string;
  name: string;
  script: string;
  groups: RunGroup[];
  goesOn?: GoingOn;
  realAfter?: number;
};

export type SymbolEdit = Extract<SymbolCall, { kind: "editSymbols" }>;

export type Card = {
  title: string;
  kind: ToolKind;
  path?: string;
  input?: ToolInput[];
  before: ToolContent[];
  after: ToolContent[];
  images?: string[];
  run?: FakeRun;
  edits?: SymbolEdit;
  outcome: "completed" | "failed";
  ms: number;
};

export type Disk = {
  read(path: string): Promise<string>;
  write(path: string, content: string): Promise<void>;
};

export type CardFromDisk = (disk: Disk) => Promise<Card>;

export type AskStep = {
  do: "ask";
  card: Card;
  yes: Step[];
  no: Step[];
  withdrawnAfter: number | undefined;
};

export type QuestionStep = {
  do: "question";
  questions: Question[];
  answered: (answers: string[]) => Step[];
  declined: Step[];
  withdrawnAfter: number | undefined;
};

export type LookUpStep = {
  do: "lookUp";
  what: LookUp;
  found: (answer: string) => Step[];
};

export type CallStep = {
  do: "call";
  what: HarnessCall;
  called: (answer: Called) => Step[];
};

export type AnswerSenderStep = { do: "answerSender"; text: string };
export type BackgroundStep = { do: "background"; working: boolean };
export type Behind = { subAgents: SubAgentList; shells: Shells; sink: Sink };
export type BehindStep = { do: "behind"; change: (behind: Behind) => Promise<void> | void };

export type Step =
  | LookUpStep
  | CallStep
  | AnswerSenderStep
  | BackgroundStep
  | BehindStep
  | { do: "say" | "think"; text: string }
  | { do: "wait"; ms: number }
  | { do: "use"; card: Card | CardFromDisk }
  | AskStep
  | QuestionStep
  | { do: "plan"; steps: PlanStep[] }
  | { do: "write"; path: string; content: string }
  | { do: "together"; steps: Step[] }
  | { do: "inSubAgent"; id: string; steps: Step[] }
  | { do: "later"; steps: Step[] }
  | { do: "acts"; acts: Act[] }
  | { do: "leavePlanMode" }
  | { do: "command"; command: AgentCommand }
  | { do: "history"; messages: number }
  | { do: "mixedHistory" }
  | { do: "compact"; before: number; summary: string }
  | { do: "forget" }
  | { do: "elsewhere" }
  | { do: "limits"; used: number }
  | { do: "small"; way: SmallWay }
  | { do: "end"; ending: Ending }
  | { do: "exit"; said: string };

export type Scenario = {
  name: string;
  about: string;
  steps: Step[];
};
