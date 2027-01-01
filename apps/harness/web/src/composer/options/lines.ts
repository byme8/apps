import type { AgentLook, AgentOption, Level, Options } from "../../link/types";

export type Choice = { agent: string; value: string | null };

export type Value = {
  kind: "value";
  key: string;
  choice: Choice;
  name: string;
  about: string | null;
  isCurrent: boolean;
  number: number | null;
  isBlocked: boolean;
};

export type Line = { kind: "blocked" | "group"; key: string; text: string } | Value;

export type Parts = {
  model: AgentOption | undefined;
  effort: AgentOption | undefined;
  switches: AgentOption[];
  choices: AgentOption[];
};

type Offer = { id: string; groups: AgentOption["groups"]; current: string | null };

export type Agent = Offer & { look: AgentLook; isOwn: boolean; reason: string | null };

export const DEFAULT = "Default";
export const NUMBERED = 9;
const NOT_PICKED = "Not picked";
const DEFAULT_MODEL = "Default model";

function isSwitch({ worth, groups }: AgentOption): boolean {
  return worth?.kind === "switch" || groups.every(({ levels }) => levels.length === 0);
}

export function partsOf(own: AgentOption[]): Parts {
  const column = (role: AgentOption["role"]): AgentOption | undefined => {
    return own.find((option) => option.role === role && !isSwitch(option));
  };

  const model = column("model");
  const effort = column("effort");
  const rest = own.filter((option) => option !== model && option !== effort);

  return {
    model,
    effort,
    switches: rest.filter(isSwitch),
    choices: rest.filter((option) => !isSwitch(option)),
  };
}

export function hasColumnsIn({ own, others }: Options): boolean {
  const { model, effort } = partsOf(own);

  return model !== undefined || effort !== undefined || others.length > 0;
}

export function pickedOf({ worth }: AgentOption): string | null {
  return worth?.kind === "choice" ? worth.value : null;
}

export function currentName(option: AgentOption): string {
  const picked = pickedOf(option);
  const levels = option.groups.flatMap((group) => group.levels);
  const none = option.isDue ? NOT_PICKED : DEFAULT;

  return levels.find(({ value }) => value === picked)?.name ?? picked ?? none;
}

export function finds(names: (string | null)[], query: string): boolean {
  const all = names.join(" ").toLowerCase();

  return query
    .toLowerCase()
    .split(/\s+/)
    .every((word) => all.includes(word));
}

function valueOf(offer: Offer, level: Level): Value {
  return {
    kind: "value",
    key: `${offer.id}:${level.value}`,
    choice: { agent: offer.id, value: level.value },
    name: level.name,
    about: level.description,
    isCurrent: level.value === offer.current,
    number: null,
    isBlocked: false,
  };
}

function valuesOf(offer: Offer, query: string): Line[] {
  return offer.groups.flatMap(({ name, levels }, at): Line[] => {
    const found = levels.filter((level) => finds([level.name, name], query));
    const values = found.map((level) => valueOf(offer, level));
    const key = `${offer.id} group ${String(at)}`;
    const isNamed = name !== null && values.length > 0;

    return isNamed ? [{ kind: "group", key, text: name }, ...values] : values;
  });
}

function defaultOf(agent: Agent, query: string): Line[] {
  if (!finds([DEFAULT_MODEL], query)) {
    return [];
  }

  const level = { value: "", name: DEFAULT_MODEL, description: null };
  const choice = { agent: agent.id, value: null };

  return [{ ...valueOf(agent, level), choice, isCurrent: agent.isOwn }];
}

export function agentsOf({ agent, blocked, look, others, own, showsOwn }: Options): Agent[] {
  const { model } = partsOf(own);
  const current = model ? pickedOf(model) : null;
  const groups = model?.groups ?? [];
  const mine: Agent = { id: agent, look, groups, current, isOwn: true, reason: null };

  const theirs = others.map((other): Agent => {
    const { id, models } = other;

    return { id, look: other.look, groups: models, current: null, isOwn: false, reason: blocked };
  });

  return (showsOwn ? [mine, ...theirs] : theirs).sort((one, other) => {
    return one.look.name.localeCompare(other.look.name);
  });
}

export function modelLines(agent: Agent, query: string): Line[] {
  const { groups, id, reason } = agent;
  const isKnown = groups.some(({ levels }) => levels.length > 0);
  const found = isKnown ? valuesOf(agent, query) : defaultOf(agent, query);
  const values = found.filter(({ kind }) => kind === "value");
  const isBlocked = reason !== null;

  const lines = found.map((line): Line => {
    const number = isBlocked ? null : values.indexOf(line) + 1;

    return line.kind === "value" ? { ...line, number, isBlocked } : line;
  });

  if (reason === null || lines.length === 0) {
    return lines;
  }

  return [{ kind: "blocked", key: `${id} blocked`, text: reason }, ...lines];
}

export function effortLines(options: Options): Line[] {
  const { effort } = partsOf(options.own);

  if (!effort) {
    return [];
  }

  return valuesOf({ id: options.agent, groups: effort.groups, current: pickedOf(effort) }, "");
}

export function pickable(lines: Line[]): Value[] {
  return lines.filter((line): line is Value => line.kind === "value" && !line.isBlocked);
}

type Lit = Value | undefined;

export function litIn(lines: Line[], cursor: string | null, isSearched: boolean): Lit {
  const values = pickable(lines);
  const current = isSearched ? undefined : values.find(({ isCurrent }) => isCurrent);

  return values.find(({ key }) => key === cursor) ?? current ?? values[0];
}

type Step = { cursor: string | null; isSearched: boolean; by: -1 | 1 };

export function stepped(lines: Line[], { cursor, isSearched, by }: Step): string | null {
  const values = pickable(lines);
  const lit = litIn(lines, cursor, isSearched);
  const at = lit ? values.indexOf(lit) + by : 0;

  return values[Math.min(Math.max(at, 0), values.length - 1)]?.key ?? null;
}
