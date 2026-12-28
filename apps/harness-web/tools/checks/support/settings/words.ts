import type { Start } from "../../app";

export type Told = { name: string; start: Start; threads: string[]; harnesses: string[] };

const COPY = "Copy";
const INSTALL = ["fake-agent install", COPY];
const FIRST = "Fake agent";
const SECOND = "Second fake agent";
const NONE_READY = ["Shown once an agent is ready."];

export const NEW_FOLDER =
  "If the installer added a folder to your PATH, start Harness again so that it is searched.";

export const NO_RUNTIME = [
  "Bun or Node",
  "Runtime missing",
  "Neither Bun 1.4 or newer nor Node 26 or newer was found on your PATH.",
  "brew install oven-sh/bun/bun",
  COPY,
];

export const NOT_CHECKED = ["Checked once the agent server runs."];
export const NOT_RUNNING = ["Shown once the agent server runs."];

export function startsIn(mode: string): string {
  const when = "When an agent starts a thread on a model without its own mode,";

  return `${when} the thread starts in ${mode}.`;
}

function ownMode(name: string, asking: string): string[] {
  return [
    "Permission mode",
    name,
    `New threads start in the mode that ${name} itself is set to.`,
    startsIn(asking),
    `Set by ${name}`,
  ];
}

function first(way: string, second = "none"): Start {
  return { env: { HARNESS_FAKE_FIRST: way, HARNESS_FAKE_SECOND: second } };
}

export const TOLD: Told[] = [
  {
    name: "one ready agent",
    start: first("ready"),
    threads: ownMode(FIRST, "Manual"),
    harnesses: [FIRST, "1.0.0", "Ready", "fake-agent"],
  },
  {
    name: "two ready agents",
    start: first("ready", "ready"),
    threads: [...ownMode(FIRST, "Manual"), ...ownMode(SECOND, "Ask first")],
    harnesses: [
      FIRST,
      "1.0.0",
      "Ready",
      "fake-agent",
      SECOND,
      "1.0.0",
      "Ready",
      "second-fake-agent",
    ],
  },
  {
    name: "a missing agent",
    start: first("missing"),
    threads: NONE_READY,
    harnesses: [FIRST, "CLI missing", "It was not found on your PATH.", ...INSTALL],
  },
  {
    name: "an old agent",
    start: first("old"),
    threads: NONE_READY,
    harnesses: [
      FIRST,
      "0.1.0",
      "CLI too old",
      "fake-agent",
      "Version 0.1.0 is installed, 1.0.0 or newer is needed.",
      ...INSTALL,
    ],
  },
  {
    name: "an unusable agent",
    start: first("unusable"),
    threads: NONE_READY,
    harnesses: [
      FIRST,
      "CLI not working",
      "fake-agent",
      "It did not report its version: It did not answer, as it was asked to.",
      ...INSTALL,
    ],
  },
];

export const MODES: [mode: string, about: string[]][] = [
  ["Manual", ["Asks before it changes or runs anything.", startsIn("this one")]],
  ["Accept edits", ["Edits files without asking.", startsIn("this one")]],
  ["Plan", ["Makes a plan first and changes nothing.", startsIn("this one")]],
  [
    "Auto",
    [
      "The agent decides what needs your permission. " +
        "Where it is not offered, a new thread starts in Manual.",
      startsIn("this one"),
    ],
  ],
  ["Bypass permissions", ["Never asks.", startsIn("this one and never asks")]],
];
