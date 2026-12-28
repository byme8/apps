import type { Appearance } from "./change";

export type TerminalAct =
  | { kind: "open" }
  | { kind: "hide" }
  | { kind: "type"; text: string; isBinary: boolean }
  | { kind: "size"; cols: number; rows: number }
  | { kind: "taken"; view: number; bytes: number };

export type TerminalPanel = { thread: number; run: number };

export type SettingsAct =
  | { kind: "checkAgain" }
  | { kind: "defaultMode"; harness: string; mode: string | null }
  | { kind: "appearance"; appearance: Appearance };

export type Theme = { chosen: Appearance; isForced: boolean; problem: string | null };

export type Program = {
  id: string;
  name: string;
  version: string | null;
  state: string;
  isTrouble: boolean;
  paths: Array<string>;
  sentence: string | null;
  command: string | null;
};

export type ModeChoice = { mode: string | null; name: string; tooltip: string | null };

export type ModeRow = {
  harness: string;
  name: string;
  value: string;
  chosen: string | null;
  about: string;
  byAgent: string;
  neverAsks: boolean;
  choices: Array<ModeChoice>;
};

export type Settings = {
  appearance: Theme;
  modes: Array<ModeRow>;
  noModes: string | null;
  server: Program;
  harnesses: Array<Program>;
  noHarnesses: string | null;
  isChecking: boolean;
  hint: string | null;
};
