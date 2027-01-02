export const LEVELS = ["plan", "asks", "edits", "reviewed", "free"] as const;

export type Level = (typeof LEVELS)[number];

export type HarnessState =
  | { kind: "ready"; path: string; version: string }
  | { kind: "missing" }
  | { kind: "tooOld"; path: string; version: string }
  | { kind: "unusable"; path: string; reason: string };

export type Mode = {
  value: string;
  name: string;
  level: Level;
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
  harnessTools: boolean;
  forking: boolean;
  modes: Mode[];
  smallRoom?: number;
};

export type Harness = Definition & { state: HarnessState };
export type OptionValue = string | boolean;

export type NamedValue = {
  value: string;
  name: string;
  description?: string;
  efforts?: string[];
  lacks?: string[];
};

export type AgentCommand = { name: string; description: string; hint?: string };

export type SessionOption = {
  id: string;
  name: string;
  description?: string;
  value: OptionValue;
  running?: OptionValue;
  groups: { name?: string; values: NamedValue[] }[];
};
