import type { Citation } from "./around";
import type { Typed } from "./intent";
import type { Icon } from "./limits";
import type { Composed } from "./standing";

export type BoxAct =
  | { kind: "upload"; number: number }
  | { kind: "giveUpUpload"; number: number }
  | { kind: "removeImage"; name: string }
  | { kind: "pasteFiles" }
  | { kind: "takeDrop"; drag: number }
  | { kind: "inserted"; number: number; typed: Typed }
  | { kind: "pickSendMode"; mode: SendMode }
  | { kind: "edit"; key: number }
  | { kind: "typeEdit"; key: number; text: string }
  | { kind: "keepEdit"; key: number; text: string }
  | { kind: "restoreEdit"; key: number }
  | { kind: "steerNow"; key: number }
  | { kind: "removeWaiting"; key: number }
  | { kind: "sendNext" }
  | { kind: "searchFiles"; number: number; typed: string }
  | { kind: "setOption"; option: string; worth: Worth }
  | { kind: "pickAgent"; agent: string; model: string | null }
  | { kind: "moveDraft"; folder: string | null };

export type SendMode = "queue" | "steer";

export type Goes = "now" | "queue" | "steer";

export type MessageBox = {
  images: Array<KeptImage>;
  isAdding: boolean;
  settled: number;
  problem: string | null;
  refusal: string | null;
  inserts: Array<Insert>;
  canSend: boolean;
  isBusy: boolean;
  goes: Goes;
  sendMode: SendMode | null;
  queue: Waiting;
};

export type KeptImage = { name: string; address: string };

export type Insert = { number: number; text: string };

export type Waiting = {
  messages: Array<WaitingMessage>;
  isHeld: boolean;
  why: string | null;
  refusal: string | null;
  editing: Editing | null;
  hasSteering: boolean;
  canSteer: boolean;
  canSendNext: boolean;
};

export type WaitingMessage = { key: number; text: string; about: string | null; canEdit: boolean };

export type Editing = { key: number; text: string };

export type AgentCommand = { name: string; description: string; hint: string | null };

export type FilesState = "reading" | "ready";

export type FoundFiles = {
  number: number;
  state: FilesState;
  paths: Array<string>;
  isCapped: boolean;
};

export type Drag = { number: number; x: number; y: number; isDropped: boolean };

export type Worth = { kind: "choice"; value: string } | { kind: "switch"; isOn: boolean };

export type Role = "model" | "effort" | "fast" | "mode" | "other";

export type Level = { value: string; name: string; description: string | null };

export type LevelGroup = { name: string | null; levels: Array<Level> };

export type AgentOption = {
  id: string;
  name: string;
  description: string | null;
  role: Role;
  worth: Worth | null;
  isDue: boolean;
  running: string | null;
  groups: Array<LevelGroup>;
};

export type AgentLook = { name: string; colour: string; icon: Icon | null };

export type OtherAgent = { id: string; look: AgentLook; models: Array<LevelGroup> };

export type Options = {
  model: string;
  effort: string | null;
  about: Array<string>;
  blocked: string | null;
  agent: string;
  look: AgentLook;
  showsOwn: boolean;
  own: Array<AgentOption>;
  others: Array<OtherAgent>;
};

export type NewTask = {
  thread: number;
  forkOf: string | null;
  composed: Composed;
  messageBox: MessageBox;
  options: Options | null;
  commands: Array<AgentCommand>;
  foundFiles: FoundFiles | null;
  citations: Array<Citation>;
  problem: string | null;
};
