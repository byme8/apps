import type { NamedValue } from "../../../protocol";

export type Model = Omit<NamedValue, "efforts"> & {
  efforts: NamedValue[];
  hasFast: boolean;
  hasAuto: boolean;
};

export const DEFAULT = "default";

export const LARGE: Model = {
  value: "large",
  name: "Fake Large",
  description: "Has every option",
  efforts: [
    { value: DEFAULT, name: "Default" },
    { value: "low", name: "Low" },
    { value: "medium", name: "Medium" },
    { value: "high", name: "High" },
    { value: "max", name: "Max" },
  ],
  hasFast: true,
  hasAuto: true,
};

const SMALL: Model = {
  value: "small",
  name: "Fake Small",
  description: "Has no effort levels, no fast mode and no Auto mode",
  efforts: [],
  hasFast: false,
  hasAuto: false,
};

export const MODELS: readonly Model[] = [LARGE, SMALL];

const AUTO: NamedValue = {
  value: "auto",
  name: "Auto",
  description: "The agent decides what needs your permission",
};

export function modesOf({ hasAuto }: Model): NamedValue[] {
  return [
    { value: DEFAULT, name: "Manual", description: "Asks before it changes or runs anything" },
    { value: "acceptEdits", name: "Accept edits", description: "Edits files without asking" },
    { value: "plan", name: "Plan", description: "Makes a plan first and changes nothing" },
    ...(hasAuto ? [AUTO] : []),
    { value: "bypassPermissions", name: "Bypass permissions", description: "Never asks" },
  ];
}

export const AGENTS: NamedValue[] = [
  { value: DEFAULT, name: "Default" },
  {
    value: "reviewer",
    name: "reviewer",
    description:
      "Reads a change and reports what is wrong with it: faults first, then what is hard to " +
      "read, then what is missing. It changes nothing itself.",
  },
  { value: "writer", name: "writer", description: "Writes documentation in short sentences." },
];
