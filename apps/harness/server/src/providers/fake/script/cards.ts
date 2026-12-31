import type {
  FileDiff,
  HarnessCall,
  LookUp,
  ToolContent,
  ToolInput,
  ToolKind,
} from "../../../protocol";
import { SYMBOL_CARDS, type SymbolChange, isSymbolCall } from "../../../symbols";
import { callTitle } from "../../threads";
import type { Card, SymbolEdit } from "./step";
import { dedent } from "./text";

const RUN_MS = 700;

type Plain = { kind: ToolKind; title: string; fields: Record<string, unknown> };

function shown(value: string): ToolContent {
  return { kind: "text", value: dedent(value) };
}

function fieldsInput(fields: Record<string, unknown>): ToolInput {
  return { kind: "fields", value: JSON.stringify(fields, null, 2) };
}

function change(title: string, path: string, content: ToolContent): Card {
  return {
    title,
    kind: "edit",
    path,
    before: [content],
    after: [content],
    outcome: "completed",
    ms: RUN_MS,
  };
}

export function edit(path: string, old: string, changed: string): Card {
  return change(`Edit ${path}`, path, { kind: "diff", value: { path, old, new: changed } });
}

export function create(path: string, content: string): Card {
  return change(`Write ${path}`, path, { kind: "diff", value: { path, new: content } });
}

export function command(line: string, about: string, output: string): Card {
  return {
    title: line.split("\n", 1)[0] ?? line,
    kind: "execute",
    input: [{ kind: "command", value: line }],
    before: [shown(about)],
    after: output === "" ? [] : [shown(output)],
    outcome: "completed",
    ms: RUN_MS,
  };
}

export function plain({ kind, title, fields }: Plain, ...result: string[]): Card {
  return {
    title,
    kind,
    input: [fieldsInput(fields)],
    before: [],
    after: result.map(shown),
    outcome: "completed",
    ms: RUN_MS,
  };
}

export function read(path: string, content: string): Card {
  return {
    title: `Read ${path}`,
    kind: "read",
    path,
    before: [],
    after: [{ kind: "text", value: content }],
    outcome: "completed",
    ms: RUN_MS,
  };
}

function lookUpTitle(what: LookUp): string {
  if (what.kind === "search") {
    return `Search the conversation for \u201C${what.words}\u201D`;
  }

  if (what.kind === "run") {
    return `Look for the run ${what.id} in this conversation`;
  }

  return `Read the conversation from entry ${what.position}`;
}

export function lookUpCard(what: LookUp): Card {
  const { kind: _, ...fields } = what;

  return plain({ kind: "lookUp", title: lookUpTitle(what), fields });
}

export const NO_CARD = new Set<HarnessCall["kind"]>(["showPage", "planEdit", "runEnded"]);

export function callCard(what: HarnessCall): Card {
  const { kind: _, ...fields } = what;

  return plain({
    kind: isSymbolCall(what) ? SYMBOL_CARDS[what.kind] : "thread",
    title: callTitle(what),
    fields,
  });
}

export function symbolEditCard(changes: SymbolChange[], files: FileDiff[]): Card {
  const approved = files.map(({ path }) => path);
  const edits: SymbolEdit = { kind: "editSymbols", folder: ".", changes, approved };
  const diffs = files.map((value) => ({ kind: "diff" as const, value }));

  return {
    title: callTitle(edits),
    kind: "edit",
    before: diffs,
    after: diffs,
    outcome: "completed",
    ms: RUN_MS,
    edits,
  };
}

export function refusedEditCard(changes: SymbolChange[], reason: string): Card {
  const { before: _, edits: __, ...card } = symbolEditCard(changes, []);

  return { ...card, before: [], after: [{ kind: "text", value: reason }], outcome: "failed" };
}

export function onPath(card: Card, path: string): Card {
  return { ...card, path };
}

export function notShown(card: Card, what: string): Card {
  return { ...card, after: [...card.after, { kind: "other", value: what }] };
}

export function failing(card: Card): Card {
  return { ...card, outcome: "failed" };
}

export function lasting(card: Card, ms: number): Card {
  return { ...card, ms };
}

export function proposedPlan(text: string): Card {
  return {
    title: "Carry out this plan",
    kind: "switchMode",
    before: [shown(text)],
    after: [shown(text)],
    outcome: "completed",
    ms: 0,
  };
}
