import type { Batch, Change, ModeRow, Program, Settings } from "../../src/link/types";

const NEW_FOLDER =
  "If the installer added a folder to your PATH, start Harness again so that it is searched.";

const BY_AGENT =
  "When an agent starts a thread on a model without its own mode, the thread starts in ";

const SERVER: Program = {
  id: "server",
  name: "Bun",
  version: "1.4.0",
  state: "Running",
  isTrouble: false,
  paths: ["/opt/homebrew/bin/bun"],
  sentence: null,
  command: null,
};

const READY: Program = {
  ...SERVER,
  id: "fake",
  name: "Fake agent",
  version: "1.0.0",
  state: "Ready",
  paths: ["fake-agent"],
};

const TROUBLED: Program = { ...READY, isTrouble: true, command: "npm install -g fake-agent" };

const MISSING: Program = {
  ...TROUBLED,
  version: null,
  state: "CLI missing",
  paths: [],
  sentence: "It was not found on your PATH.",
};

const OLD: Program = {
  ...TROUBLED,
  id: "old",
  name: "Old agent",
  version: "0.9.0",
  state: "CLI too old",
  sentence: "Version 0.9.0 is installed, 1.0.0 or newer is needed.",
};

const UNUSABLE: Program = {
  ...TROUBLED,
  id: "unusable",
  name: "Broken agent",
  version: null,
  state: "CLI not working",
  sentence: "It did not report its version: it ended with code 1.",
};

const NO_RUNTIME: Program = {
  ...SERVER,
  name: "Bun or Node",
  version: null,
  state: "Runtime missing",
  isTrouble: true,
  paths: [],
  sentence: "Neither Bun 1.4 or newer nor Node 26 or newer was found on your PATH.",
  command: "brew install oven-sh/bun/bun",
};

const MODES: ModeRow = {
  harness: "fake",
  name: "Fake agent",
  value: "Set by Fake agent",
  chosen: null,
  about: "New threads start in the mode that Fake agent itself is set to.",
  byAgent: `${BY_AGENT}Manual.`,
  neverAsks: false,
  choices: [
    { mode: null, name: "Set by Fake agent", tooltip: "The mode of its own settings" },
    { mode: "default", name: "Manual", tooltip: "Asks before each change" },
    { mode: "plan", name: "Plan", tooltip: null },
    { mode: "auto", name: "Auto", tooltip: "Decides by itself\nNot on every model" },
    { mode: "bypass", name: "Bypass permissions", tooltip: "Accepts every tool" },
  ],
};

const NEVER_ASKS: ModeRow = {
  ...MODES,
  value: "Bypass permissions",
  chosen: "bypass",
  about: "Never asks.",
  byAgent: `${BY_AGENT}this one and never asks.`,
  neverAsks: true,
};

export const SETTINGS: Settings = {
  devices: {
    isOn: false,
    canShare: true,
    canPair: false,
    waits: null,
    trouble: null,
    hasPortTaken: false,
    code: null,
    devices: [],
  },
  appearance: { chosen: "system", isForced: false, problem: null },
  modes: [MODES],
  noModes: null,
  server: SERVER,
  harnesses: [READY],
  noHarnesses: null,
  isChecking: false,
  hint: null,
};

function batch(changed: Partial<Settings>): Batch {
  const changes: Change[] = [
    { kind: "appearance", appearance: "light" },
    { kind: "settings", settings: { ...SETTINGS, ...changed } },
  ];

  return { number: 1, whole: true, changes };
}

export const SETTINGS_BATCHES: Record<string, Batch> = {
  usual: batch({}),
  troubled: batch({
    modes: [],
    noModes: "Shown once an agent is ready.",
    harnesses: [MISSING, OLD, UNUSABLE],
    hint: NEW_FOLDER,
  }),
  checking: batch({ isChecking: true }),
  forced: batch({ appearance: { chosen: "dark", isForced: true, problem: null } }),
  unsaved: batch({
    appearance: {
      chosen: "light",
      isForced: false,
      problem: "Theme not saved: Permission denied (os error 13)",
    },
  }),
  "never-asks": batch({ modes: [NEVER_ASKS] }),
  none: batch({
    modes: [],
    noModes: "Shown once the agent server runs.",
    server: NO_RUNTIME,
    harnesses: [],
    noHarnesses: "Checked once the agent server runs.",
    hint: NEW_FOLDER,
  }),
};
