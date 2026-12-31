export type RunState = "ok" | "failed" | "stopped" | "refused";

export interface ChangedFile {
  path: string;
  address: string;
  what: "changed" | "made" | "deleted";
  old?: string;
  new?: string;
  withheld?: string;
}

export interface Changes {
  files: ChangedFile[];
  leftOut: number;
  problem?: string;
}

export type Happening =
  | { type: "step.start"; step: number; parent: number; name: string }
  | { type: "step.end"; step: number; ok: boolean; ms: number; error?: string }
  | { type: "progress"; step: number; done: number; total: number; label?: string }
  | { type: "log"; step: number; text: string }
  | { type: "command.start"; command: number; parent: number; text: string }
  | { type: "command.line"; command: number; line: string }
  | { type: "command.end"; command: number; code: number; ms: number; characters: number }
  | { type: "refused"; parent: number; what: string; reason: string }
  | ({ type: "changed" } & Changes)
  | { type: "end"; state: RunState; ms: number; result?: string; error?: string };

export type RunEvent = { at: number } & Happening;

export type RunPatch = { id?: string; name?: string; script?: string; events?: RunEvent[] };

export interface ClosedPath {
  path: RegExp;
  reason: string;
}

export interface FileRules {
  problem?: string;
  read?: (path: string) => boolean;
  change?: (path: string) => boolean;
}

export interface Policy {
  ruleFiles: string[];
  ownFolders: string[];
  closed: ClosedPath[];
  fileRules: FileRules;
}

export interface EndedShell {
  pid: number;
  ended: number;
}

export interface Indexed {
  at: number;
  address: string;
  inside: number;
}

export interface Sources {
  indexed(paths: string[]): Promise<Indexed[]>;
  keep(): Promise<void>;
  compare(): Promise<Changes>;
}

export interface RunOptions {
  sources?: Sources;
  id: string;
  cwd: string;
  files: string;
  policy: Policy;
  onEvents: (events: RunEvent[]) => void;
  onShells?: (shells: EndedShell[]) => void;
  program?: string;
}

export interface RunSettings {
  folder: string;
  waitMs?: number;
}

export interface Ended {
  state: RunState;
  ms: number;
  report: string;
}

export interface Run {
  ended: Promise<Ended>;
  stop: () => Promise<Ended>;
  goOn: () => string | undefined;
}

export interface Prepared {
  script: string;
  code: string;
  lines?: number[];
}

export interface ShellOptions {
  cwd?: string;
  env?: Record<string, string>;
  allowFail?: boolean;
  timeout?: number;
}

export interface Outcome {
  command: number;
  code: number;
  stdout: string;
  stderr: string;
  broken?: string;
}

export type FileRequest =
  | { do: "read" | "replace" | "remove"; file: string }
  | { do: "list" | "find"; file: string; ignored: boolean }
  | { do: "write"; file: string; content: string };

export type Request = { do: "sh"; command: string; options: ShellOptions } | FileRequest;

export interface Failure {
  message: string;
  refused: boolean;
  command?: number;
  line?: number;
}

export type ToWorker =
  | { type: "start"; code: string; lines?: number[]; cwd: string; files: string }
  | { type: "answer"; call: number; value: unknown }
  | { type: "failure"; call: number; failure: Failure };

export type FromWorker =
  | { type: "ready" }
  | { type: "event"; event: Happening }
  | { type: "call"; call: number; step: number; request: Request }
  | { type: "done"; result?: string }
  | { type: "failed"; failure: Failure };
