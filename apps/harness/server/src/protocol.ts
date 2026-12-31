import type { LookUp } from "./lookup";
import type { LimitWindow } from "./providers/provider";
import type { ShellLook, Task } from "./providers/tasks";
import type { IndexCall } from "./symbols";
import type { EndedShell, RunPatch } from "./workers/types";

export const PROTOCOL_VERSION = 21;

export const SHARED_OPTIONS = {
  model: "model",
  effort: "effort",
  fast: "fast",
  mode: "mode",
} as const;

export type HarnessState =
  | { kind: "ready"; path: string; version: string }
  | { kind: "missing" }
  | { kind: "tooOld"; path: string; version: string }
  | { kind: "unusable"; path: string; reason: string };

export type Mode = {
  value: string;
  name: string;
  description?: string;
  isLimited?: boolean;
  neverAsks?: boolean;
};

export type Icon = { viewBox: string; path: string };

export type Definition = {
  id: string;
  name: string;
  colour: string;
  icon?: Icon;
  installCommand: string;
  signInCommand: string;
  minVersion: string;
  steering: boolean;
  images: boolean;
  askingMode: string;
  modes: Mode[];
  smallRoom?: number;
};

export type Harness = Definition & { state: HarnessState };

export type OptionValue = string | boolean;
export type NamedValue = { value: string; name: string; description?: string; efforts?: string[] };
export type AgentCommand = { name: string; description: string; hint?: string };

export type SessionOption = {
  id: string;
  name: string;
  description?: string;
  value: OptionValue;
  groups: { name?: string; values: NamedValue[] }[];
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
  | "thread"
  | "other";

export type { LookUp };
export type Place = { under?: number; group?: string; top?: boolean };

export type HarnessCall =
  | {
      kind: "createThread";
      prompt: string;
      title?: string;
      folder?: string;
      agent?: string;
      model?: string;
      effort?: string;
      place?: Place;
    }
  | { kind: "showPage"; title: string; html?: string; path?: string }
  | { kind: "listAgents" }
  | { kind: "stopThread"; thread: number }
  | { kind: "settleThread"; thread?: number; below?: boolean }
  | { kind: "listThreads"; from?: number }
  | { kind: "readThread"; thread: number; position?: number; count?: number; from?: number }
  | { kind: "sendMessage"; thread: number; text: string }
  | { kind: "runEnded"; run: string; name: string; report: string }
  | { kind: "organiseThreads"; threads: number[]; place: Place }
  | { kind: "createGroup"; name: string }
  | { kind: "editGroup"; group: string; name?: string; notes?: string; revision?: number }
  | IndexCall;

export type About = { thread: number; title: string };
export type Called = { text: string; failed: boolean; about?: About; files?: FileDiff[] };

export type Ask = {
  lookUp(what: LookUp): Promise<string>;
  call(what: HarnessCall): Promise<Called>;
};

export type ToolStatus =
  "pending" | "inProgress" | "completed" | "declined" | "rejected" | "withdrawn" | "failed";

export type ToolContent =
  | { kind: "text"; value: string }
  | { kind: "diff"; value: FileDiff }
  | { kind: "other"; value: string };

export type FileDiff = { path: string; old?: string; new: string };
export type ToolInput = { kind: "command" | "fields"; value: string };

export type ToolPatch = {
  id: string;
  title?: string;
  kind?: ToolKind;
  status?: ToolStatus;
  content?: ToolContent[];
  paths?: string[];
  input?: ToolInput[];
  thread?: number;
  images?: string[];
  run?: RunPatch;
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

export type SubAgent = {
  id: string;
  name: string;
  kind?: string;
  state: "working" | "done" | "failed" | "stopped";
  started: number;
  ended?: number;
  context?: number;
  doing?: string;
};

export type SubAgentStep =
  | { event: "asked"; data: { text: string } }
  | { event: "text" | "thought"; data: Chunk }
  | { event: "tool"; data: ToolPatch }
  | { event: "plan"; data: PlanStep[] };

export type Update =
  | { event: "subAgentStep"; data: { id: string; step: SubAgentStep } }
  | { event: "text" | "thought"; data: Chunk }
  | { event: "tool"; data: ToolPatch }
  | { event: "permission"; data: { request: number; tool: ToolPatch; choices: Choice[] } }
  | { event: "question"; data: { request: number; tool: ToolPatch; questions: Question[] } }
  | { event: "permissionClosed" | "questionClosed"; data: { request: number } }
  | { event: "lookUp"; data: { lookup: number; what: LookUp } }
  | { event: "harnessCall"; data: { call: number; what: HarnessCall } }
  | { event: "background"; data: { working: boolean } }
  | { event: "subAgents"; data: { list: SubAgent[] } }
  | { event: "tasks"; data: { list: Task[] } }
  | { event: "process"; data: { pid: number; look: ShellLook } }
  | { event: "runShells"; data: { shells: EndedShell[] } }
  | { event: "plan"; data: PlanStep[] }
  | { event: "options"; data: SessionOption[] }
  | { event: "turnEnded"; data: { reason: StopReason; unread?: number[]; continues?: boolean } }
  | { event: "read"; data: { message: number } }
  | { event: "title"; data: { title: string } }
  | { event: "usage"; data: { used: number; size: number; compactsAt?: number } }
  | { event: "limits"; data: { windows: LimitWindow[] } }
  | { event: "compacted"; data: { id: string; automatic: boolean; before: number } }
  | { event: "summary"; data: { id: string; text: string } }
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
