import type {
  AgentCommand,
  LookUp,
  PlanStep,
  Question,
  ToolContent,
  ToolInput,
  ToolKind,
  Update,
} from "../../../protocol";
import type { SmallWay } from "../environment";
import type { Act } from "./act";

export type Ending = Extract<Update, { event: "turnEnded" }> | Extract<Update, { event: "failed" }>;

export type Card = {
  title: string;
  kind: ToolKind;
  path?: string;
  input?: ToolInput[];
  before: ToolContent[];
  after: ToolContent[];
  outcome: "completed" | "failed";
  ms: number;
};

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

export type Step =
  | LookUpStep
  | { do: "say" | "think"; text: string }
  | { do: "wait"; ms: number }
  | { do: "use"; card: Card }
  | AskStep
  | QuestionStep
  | { do: "plan"; steps: PlanStep[] }
  | { do: "together"; steps: Step[] }
  | { do: "later"; steps: Step[] }
  | { do: "acts"; acts: Act[] }
  | { do: "leavePlanMode" }
  | { do: "command"; command: AgentCommand }
  | { do: "history"; messages: number }
  | { do: "forget" }
  | { do: "elsewhere" }
  | { do: "small"; way: SmallWay }
  | { do: "end"; ending: Ending }
  | { do: "exit"; said: string };

export type Scenario = {
  name: string;
  about: string;
  steps: Step[];
};
