import type {
  Answer,
  Ask,
  Definition,
  HarnessState,
  OptionValue,
  ScenarioInfo,
  SessionOption,
  Update,
} from "../protocol";

export type Sink = (update: Update) => void;
export type Host = { folder: string; symbols: boolean; sink: Sink; ask: Ask };

export interface Manual {
  act(act: Record<string, unknown>, speed: string): Promise<void>;
  play(scenario: string, speed: string, hold: number | undefined): void;
  playback(control: string): void;
  save(name: string, about: string): void;
}

export type Image = { mime: string; data: string };

export type Message = {
  id: number;
  uuid: string;
  text: string;
  images: Image[];
  context?: string | undefined;
};

export type Known = { session: string; mark?: string | undefined; sent: string[] };

export interface Session {
  readonly id: string;
  readonly mark?: string | undefined;
  readonly read: string[];
  readonly manual?: Manual | undefined;
  options(): SessionOption[];
  prompt(message: Message): void;
  steer(message: Message): void | Promise<void>;
  answer(request: number, choice: string): void;
  reply(request: number, answers: Answer[] | null): void;
  setOption(option: string, value: OptionValue): Promise<SessionOption[]>;
  interrupt(): Promise<void>;
  stopTask(task: string): Promise<void>;
  close(): Promise<void>;
}

export type Question = { instructions: string; text: string; form: object; signal: AbortSignal };
export type Small = { room: number; answer(question: Question): Promise<unknown> };

export type LimitWindow = {
  id: string;
  kind: "session" | "weekly" | "monthly" | "other";
  label: string;
  used: number;
  resetsAt?: number;
  minutes?: number;
  model?: string;
};

export type Limits = { kind: "windows"; plan?: string; windows: LimitWindow[] } | { kind: "none" };

export interface Provider {
  readonly definition: Definition;
  readonly small?: Small | undefined;
  readiness(): Promise<HarnessState>;
  limits(signal: AbortSignal): Promise<Limits>;
  offer(signal: AbortSignal): Promise<SessionOption[]>;
  create(host: Host): Promise<Session>;
  resume(host: Host, known: Known): Promise<Session>;
  fork(host: Host, known: Known): Promise<Session>;
  scenarios?(): ScenarioInfo[];
}
