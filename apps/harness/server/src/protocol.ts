export const PROTOCOL_VERSION = 4;

export type HarnessState =
  | { kind: "ready"; path: string; version: string }
  | { kind: "missing" }
  | { kind: "tooOld"; path: string; version: string }
  | { kind: "unusable"; path: string; reason: string };

export type Definition = {
  id: string;
  name: string;
  installCommand: string;
  signInCommand: string;
  minVersion: string;
  steering: boolean;
  images: boolean;
  smallRoom?: number;
};

export type Harness = Definition & { state: HarnessState };

export type OptionValue = string | boolean;
export type NamedValue = { value: string; name: string; description?: string };
export type AgentCommand = { name: string; description: string; hint?: string };
export type ValueGroup = { name?: string; values: NamedValue[] };

export type SessionOption = {
  id: string;
  name: string;
  description?: string;
  value: OptionValue;
  groups: ValueGroup[];
};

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
  | "other";

export type LookUp =
  | { kind: "search"; words: string }
  | { kind: "read"; position: number; count: number; from?: number };

export type Ask = (what: LookUp) => Promise<string>;

export type ToolStatus =
  "pending" | "inProgress" | "completed" | "declined" | "rejected" | "withdrawn" | "failed";

export type FileDiff = { path: string; old?: string; new: string };

export type ToolContent =
  | { kind: "text"; value: string }
  | { kind: "diff"; value: FileDiff }
  | { kind: "other"; value: string };

export type ToolInput = { kind: "command" | "fields"; value: string };

export type ToolPatch = {
  id: string;
  title?: string;
  kind?: ToolKind;
  status?: ToolStatus;
  content?: ToolContent[];
  paths?: string[];
  input?: ToolInput[];
};

export type Choice = { id: string; name: string; allows: boolean };
export type QuestionChoice = { label: string; description: string; preview?: string };

export type Question = {
  header: string;
  text: string;
  multiple: boolean;
  choices: QuestionChoice[];
};

export type Answer = { labels: string[]; other?: string };
export type PlanStep = { text: string; progress: "pending" | "inProgress" | "completed" };
export type Chunk = { messageId?: string; text: string };

export type StopReason =
  "endTurn" | "maxTokens" | "maxTurnRequests" | "refusal" | "cancelled" | "unknown";

export type SessionFailure = {
  kind: "signIn" | "agent" | "folder";
  message: string;
  detail: string;
  sessionEnded: boolean;
};

export type Speed = "slow" | "real" | "fast";
export type ScenarioGroup = "replies" | "tools" | "requests" | "failures" | "threads" | "saved";
export type ScenarioInfo = { name: string; about: string; group: ScenarioGroup };
export type OpenTool = { id: string; title: string; output: string };
export type OpenRequest = { id: string; title: string; asked: string };
export type TurnEnd = StopReason | "signIn" | "failed" | "crashed";

export type Heard =
  | { kind: "message"; text: string; images: number; steered: boolean }
  | { kind: "answer"; asked: string; choice: string }
  | { kind: "reply"; asked: string; answers: string[] | null }
  | { kind: "option"; name: string; value: string }
  | { kind: "stop" }
  | { kind: "ended"; how: TurnEnd };

export type ManualState = {
  inTurn: boolean;
  scenario?: string;
  paused: boolean;
  living: boolean;
  canSave: boolean;
  tools: OpenTool[];
  requests: OpenRequest[];
};

export type Update =
  | { event: "text" | "thought"; data: Chunk }
  | { event: "tool"; data: ToolPatch }
  | { event: "permission"; data: { request: number; tool: ToolPatch; choices: Choice[] } }
  | { event: "question"; data: { request: number; tool: ToolPatch; questions: Question[] } }
  | { event: "permissionClosed" | "questionClosed"; data: { request: number } }
  | { event: "lookUp"; data: { lookup: number; what: LookUp } }
  | { event: "plan"; data: PlanStep[] }
  | { event: "options"; data: SessionOption[] }
  | { event: "turnEnded"; data: { reason: StopReason; unread?: number[]; continues?: boolean } }
  | { event: "title"; data: { title: string } }
  | { event: "usage"; data: { used: number; size: number } }
  | { event: "commands"; data: AgentCommand[] }
  | { event: "session"; data: { session: string } }
  | { event: "mark"; data: { mark: string } }
  | { event: "failed"; data: SessionFailure & { unread?: number[] } }
  | { event: "heard"; data: { what?: Heard; state: ManualState } };

export type Outgoing =
  | { id: number; result: unknown }
  | { id: number; error: { code: ErrorCode; message: string; detail?: string } }
  | (Update & { thread: number });

export type ErrorCode =
  | "badRequest"
  | "unknownThread"
  | "notReady"
  | "signIn"
  | "agent"
  | "folder"
  | "sessionGone"
  | "noTurn"
  | "limit"
  | "timeOut"
  | "refused";

export class RequestError extends Error {
  constructor(
    readonly code: ErrorCode,
    message: string,
    readonly detail?: string,
  ) {
    super(message);
  }
}
