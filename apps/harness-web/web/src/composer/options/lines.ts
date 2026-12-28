import type { AgentOption, Level, Options } from "../../link/types";

export type Choice = { agent: string; value: string | null };

export type Value = {
  kind: "value";
  key: string;
  choice: Choice;
  name: string;
  agent: string | null;
  about: string | null;
  isCurrent: boolean;
  number: number | null;
  isBlocked: boolean;
};

export type Line = { kind: "agent" | "blocked" | "group"; key: string; text: string } | Value;

export type Parts = {
  model: AgentOption | undefined;
  effort: AgentOption | undefined;
  switches: AgentOption[];
  choices: AgentOption[];
};

type Agent = { id: string; name: string; groups: AgentOption["groups"]; current: string | null };
type Sought = { ownName: string; order: string[]; query: string };

export const DEFAULT = "Default";
export const NUMBERED = 9;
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

export function pickedOf({ worth }: AgentOption): string | null {
  return worth?.kind === "choice" ? worth.value : null;
}

export function currentName(option: AgentOption): string {
  const picked = pickedOf(option);
  const levels = option.groups.flatMap((group) => group.levels);

  return levels.find(({ value }) => value === picked)?.name ?? picked ?? DEFAULT;
}

export function finds(names: (string | null)[], query: string): boolean {
  const all = names.join(" ").toLowerCase();

  return query
    .toLowerCase()
    .split(/\s+/)
    .every((word) => all.includes(word));
}

function valueOf(agent: Agent, level: Level, isTold: boolean): Value {
  return {
    kind: "value",
    key: `${agent.id}:${level.value}`,
    choice: { agent: agent.id, value: level.value },
    name: level.name,
    agent: isTold ? agent.name : null,
    about: level.description,
    isCurrent: level.value === agent.current,
    number: null,
    isBlocked: false,
  };
}

function valuesOf(agent: Agent, query: string, isTold: boolean): Line[] {
  const told = isTold ? agent.name : null;

  return agent.groups.flatMap(({ name, levels }, at): Line[] => {
    const found = levels.filter((level) => finds([level.name, name, told], query));
    const values = found.map((level) => valueOf(agent, level, isTold));
    const key = `${agent.id} group ${String(at)}`;

    const isNamed = name !== null && values.length > 0;

    return isNamed ? [{ kind: "group", key, text: name }, ...values] : values;
  });
}

function defaultOf(agent: Agent, query: string, isOwn: boolean): Line[] {
  if (!finds([DEFAULT_MODEL, agent.name], query)) {
    return [];
  }

  const level = { value: "", name: DEFAULT_MODEL, description: null };
  const choice = { agent: agent.id, value: null };

  return [{ ...valueOf(agent, level, true), choice, isCurrent: isOwn }];
}

function agentsOf(options: Options, ownName: string): Agent[] {
  const { agent, own, others, showsOwn } = options;
  const { model } = partsOf(own);
  const current = model ? pickedOf(model) : null;
  const mine: Agent = { id: agent, name: ownName, groups: model?.groups ?? [], current };

  const theirs = others.map(({ id, name, models }): Agent => {
    return { id, name, groups: models, current: null };
  });

  return showsOwn ? [mine, ...theirs] : theirs;
}

export function orderOf(options: Options): string[] {
  return [options.agent, ...options.others.map(({ id }) => id)];
}

function headOf(agent: Agent, reason: string | null): Line[] {
  const { id, name } = agent;
  const head: Line = { kind: "agent", key: `${id} name`, text: name };

  return reason ? [head, { kind: "blocked", key: `${id} blocked`, text: reason }] : [head];
}

function linesOf(agent: Agent, options: Options, query: string): Line[] {
  const hasOthers = options.others.length > 0;
  const isOwn = agent.id === options.agent;
  const reason = isOwn ? null : options.blocked;
  const isKnown = agent.groups.some(({ levels }) => levels.length > 0);
  const found = isKnown ? valuesOf(agent, query, hasOthers) : [];
  const lines = isKnown || !hasOthers ? found : defaultOf(agent, query, isOwn);

  const told = lines.map((line): Line => {
    return line.kind === "value" ? { ...line, isBlocked: reason !== null } : line;
  });

  return hasOthers && told.length > 0 ? [...headOf(agent, reason), ...told] : told;
}

export function modelLines(options: Options, { ownName, order, query }: Sought): Line[] {
  const place = ({ id }: Agent): number => (order.includes(id) ? order.indexOf(id) : order.length);
  const agents = agentsOf(options, ownName).sort((one, other) => place(one) - place(other));
  const lines = agents.flatMap((agent) => linesOf(agent, options, query));
  const numbers = new Map(pickable(lines).map(({ key }, at) => [key, at + 1]));

  return lines.map((line) => {
    return line.kind === "value" ? { ...line, number: numbers.get(line.key) ?? null } : line;
  });
}

export function effortLines(options: Options): Line[] {
  const { effort } = partsOf(options.own);

  if (!effort) {
    return [];
  }

  const { groups } = effort;
  const agent = { id: options.agent, name: "", groups, current: pickedOf(effort) };

  return valuesOf(agent, "", false);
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
