import type { Definition, Level, Mode, NamedValue } from "../../protocol";
import { nextStricter } from "../levels";
import { canFork, hasHarnessTools } from "./environment";
import { DEFAULT, LARGE, MODELS, type Model, modesOf } from "./options/models";

const VERSION = "1.0.0";

export type Persona = {
  definition: Definition;
  models: readonly Model[];
  modesOf(model: Model): NamedValue[];
  hasAgents: boolean;
  knowsClear: boolean;
  keepsMode: boolean;
  folder: string | undefined;
};

type Traits = Pick<Definition, "colour" | "steering" | "images"> & { modes: NamedValue[] };

export function programOf(id: string): string {
  return `${id}-agent`;
}

const LEVEL_OF: Readonly<Record<string, Level>> = {
  plan: "plan",
  [DEFAULT]: "asks",
  acceptEdits: "edits",
  auto: "reviewed",
  bypassPermissions: "free",
};

export function stricterMode(offered: NamedValue[], lost: string): string {
  return nextStricter(knownModes(offered), LEVEL_OF[lost] ?? "asks")?.value ?? DEFAULT;
}

function knownModes(modes: NamedValue[]): Mode[] {
  return modes.map((mode) => ({
    ...mode,
    level: LEVEL_OF[mode.value] ?? "asks",
    ...(mode.value === "auto" ? { isLimited: true } : {}),
    ...(mode.value === "bypassPermissions" ? { neverAsks: true } : {}),
  }));
}

function definitionOf(id: string, name: string, { modes, ...traits }: Traits): Definition {
  return {
    id,
    name,
    installCommand: `${programOf(id)} install`,
    signInCommand: `${programOf(id)} login`,
    minVersion: VERSION,
    harnessTools: hasHarnessTools(id),
    forking: canFork(id),
    modes: knownModes(modes),
    ...traits,
  };
}

const SECOND_MODELS: readonly Model[] = [
  {
    value: "wide",
    name: "Second Wide",
    description: "Has effort levels",
    efforts: [
      { value: "low", name: "Light" },
      { value: "medium", name: "Normal" },
      { value: "deep", name: "Deep" },
    ],
    hasFast: false,
    hasAuto: false,
  },
  {
    value: "small",
    name: "Second Small",
    description: "Has no effort levels",
    efforts: [],
    hasFast: false,
    hasAuto: false,
  },
];

const SECOND_MODES: NamedValue[] = [
  { value: DEFAULT, name: "Ask first", description: "Asks before it changes or runs anything" },
  { value: "acceptEdits", name: "Edit freely", description: "Edits files without asking" },
  { value: "bypassPermissions", name: "Full access", description: "Never asks" },
];

export const FIRST: Persona = {
  definition: definitionOf("fake", "Fake agent", {
    colour: "#6d5df6",
    modes: modesOf(LARGE),
    steering: true,
    images: true,
  }),
  models: MODELS,
  modesOf,
  hasAgents: true,
  knowsClear: true,
  keepsMode: false,
  folder: undefined,
};

export const SECOND: Persona = {
  definition: definitionOf("second-fake", "Second fake agent", {
    colour: "#00798e",
    modes: SECOND_MODES,
    steering: false,
    images: false,
  }),
  models: SECOND_MODELS,
  modesOf: () => SECOND_MODES,
  hasAgents: false,
  knowsClear: false,
  keepsMode: true,
  folder: "second",
};

export function inName(text: string, { definition }: Persona): string {
  return text.replaceAll("fake agent", definition.name.toLowerCase());
}
