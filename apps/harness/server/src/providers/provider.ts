import type {
  Answer,
  Definition,
  HarnessState,
  OptionValue,
  ScenarioInfo,
  SessionOption,
  Update,
} from "../protocol";

export type Sink = (update: Update) => void;

export interface Manual {
  act(act: Record<string, unknown>, speed: string): void;
  play(scenario: string, speed: string, hold: number | undefined): void;
  playback(control: string): void;
  save(name: string, about: string): void;
}

export type Image = { mime: string; data: string };
export type Message = { id: number; uuid: string; text: string; images: Image[] };
export type Known = { session: string; mark?: string | undefined; sent: string[] };

export interface Session {
  readonly id: string;
  readonly mark?: string | undefined;
  readonly read: string[];
  readonly manual?: Manual | undefined;
  options(): SessionOption[];
  prompt(message: Message): void;
  steer(message: Message): void;
  answer(request: number, choice: string): void;
  reply(request: number, answers: Answer[] | null): void;
  setOption(option: string, value: OptionValue): Promise<SessionOption[]>;
  interrupt(): Promise<void>;
  close(): Promise<void>;
}

export interface Provider {
  readonly definition: Definition;
  readiness(): Promise<HarnessState>;
  create(folder: string, sink: Sink): Promise<Session>;
  resume(folder: string, known: Known, sink: Sink): Promise<Session>;
  scenarios?(): ScenarioInfo[];
}
