import type { About, Called, HarnessCall, ToolPatch } from "../protocol";
import { type IndexCall, changedPaths } from "../symbols";
import { startOf } from "../text";

const TITLE_CHARS = 80;
const PLAIN_TITLE = "Start a thread";
const TASK_TITLE = "Give a task";
const LIST_TITLE = "List the threads";
const AGENTS_TITLE = "List the agents";

type Kind = HarnessCall["kind"];

function firstLineOf(value: unknown): string {
  return typeof value === "string" ? (value.trim().split("\n", 1)[0]?.trim() ?? "") : "";
}

function threadTitle(prompt: unknown, title: unknown): string {
  const named = firstLineOf(title) || firstLineOf(prompt);

  return named ? `${PLAIN_TITLE} \u201C${startOf(named, TITLE_CHARS)}\u201D` : PLAIN_TITLE;
}

function taskTitle(prompt: unknown, title: unknown, thread: unknown): string {
  if (typeof thread === "number") {
    return `Give a task to thread ${thread}`;
  }

  const named = firstLineOf(title) || firstLineOf(prompt);

  return named ? `${TASK_TITLE} ${quoted(named)}` : TASK_TITLE;
}

function reportTitle(line: unknown): string {
  const named = firstLineOf(line);

  return named ? `Report ${quoted(named)}` : "Report";
}

function quoted(name: string): string {
  return `\u201C${startOf(name, TITLE_CHARS)}\u201D`;
}

function targetOf(place: unknown): string | undefined {
  const { under, group, top } = (place ?? {}) as Record<string, unknown>;
  const name = firstLineOf(group);

  const targets = [
    ...(typeof under === "number" ? [`under thread ${under}`] : []),
    ...(name ? [`to ${quoted(name)}`] : []),
    ...(top === true ? ["to the top level"] : []),
  ];

  return targets.length === 1 ? targets[0] : undefined;
}

function moveTitle(threads: unknown, place: unknown): string {
  const count = Array.isArray(threads) ? threads.length : 0;
  const moved = `Move ${count} ${count === 1 ? "thread" : "threads"}`;
  const target = targetOf(place);

  return target ? `${moved} ${target}` : moved;
}

function settleTitle(thread: unknown): string {
  return typeof thread === "number" ? `Settle thread ${thread}` : "Settle this thread";
}

function createGroupTitle(name: unknown): string {
  const named = firstLineOf(name);

  return named ? `Create the group ${quoted(named)}` : "Create a group";
}

function editGroupTitle(group: unknown, name: unknown, notes: unknown): string {
  const old = firstLineOf(group);
  const changed = firstLineOf(name);
  const named = old ? quoted(old) : "a group";

  if (notes !== undefined) {
    return `Change the notes of ${named}`;
  }

  if (name === undefined) {
    return `Read the notes of ${named}`;
  }

  return old && changed ? `Rename the group ${named} to ${quoted(changed)}` : "Rename a group";
}

function outlineTitle(paths: unknown): string {
  const named = Array.isArray(paths) ? paths.map(firstLineOf).filter(Boolean) : [];

  return `Outline ${startOf(named.join(", "), TITLE_CHARS) || "the folder"}`;
}

function symbolTitle(address: unknown): string {
  return `Read ${startOf(firstLineOf(address), TITLE_CHARS) || "a symbol"}`;
}

function searchTitle(query: unknown): string {
  const named = firstLineOf(query);

  return named ? `Search the symbols for ${quoted(named)}` : "Search the symbols";
}

function usesTitle(sought: unknown): string {
  const named = firstLineOf(sought);

  return named ? `Find uses of ${quoted(named)}` : "Find uses";
}

function editTitle(changes: unknown): string {
  const paths = changedPaths(changes);

  return paths.length > 1 ? `Edit ${paths.length} files` : `Edit ${paths[0] ?? "symbols"}`;
}

function indexTitle(what: IndexCall): string {
  switch (what.kind) {
    case "outline":
      return outlineTitle(what.paths);
    case "readSymbol":
      return symbolTitle(what.address);
    case "searchSymbols":
      return searchTitle(what.query);
    case "symbolUses":
      return usesTitle(what.text);
    case "planEdit":
    case "editSymbols":
      return editTitle(what.changes);
    case "indexedFiles":
    case "sourceFiles":
    case "keepSources":
    case "compareSources":
      return "Look at the source files";
  }
}

export function callTitle(what: HarnessCall): string {
  switch (what.kind) {
    case "showPage":
      return `Show ${quoted(what.title)}`;
    case "createThread":
      return threadTitle(what.prompt, what.title);
    case "listAgents":
      return AGENTS_TITLE;
    case "stopThread":
      return `Stop thread ${what.thread}`;
    case "settleThread":
      return settleTitle(what.thread);
    case "listThreads":
      return LIST_TITLE;
    case "readThread":
      return `Read thread ${what.thread}`;
    case "sendMessage":
      return `Write to thread ${what.thread}`;
    case "organiseThreads":
      return moveTitle(what.threads, what.place);
    case "createGroup":
      return createGroupTitle(what.name);
    case "editGroup":
      return editGroupTitle(what.group, what.name, what.notes);
    case "giveTask":
      return taskTitle(what.prompt, what.title, what.thread);
    case "report":
      return reportTitle(what.line);
    case "runEnded":
      return what.name;
    default:
      return indexTitle(what);
  }
}

function doneTitle(kind: Kind, title: string): string {
  switch (kind) {
    case "createThread":
      return `Started \u201C${title}\u201D`;
    case "listAgents":
      return AGENTS_TITLE;
    case "stopThread":
      return `Stopped \u201C${title}\u201D`;
    case "settleThread":
      return `Settled \u201C${title}\u201D`;
    case "listThreads":
      return LIST_TITLE;
    case "readThread":
      return `Read \u201C${title}\u201D`;
    case "sendMessage":
      return `Wrote to \u201C${title}\u201D`;
    case "giveTask":
      return `Gave a task to \u201C${title}\u201D`;
    case "report":
    case "showPage":
    case "organiseThreads":
    case "createGroup":
    case "editGroup":
    case "outline":
    case "readSymbol":
    case "searchSymbols":
    case "symbolUses":
    case "planEdit":
    case "editSymbols":
    case "runEnded":
    case "indexedFiles":
    case "sourceFiles":
    case "keepSources":
    case "compareSources":
      return title;
  }
}

export function aboutPatch(
  kind: Kind,
  { thread, title }: About,
): Pick<ToolPatch, "title" | "thread"> {
  return { title: doneTitle(kind, title), thread };
}

export function finished(
  kind: Kind,
  { text, failed, about }: Called,
): Pick<ToolPatch, "status" | "content" | "title" | "thread"> {
  return {
    status: failed ? "failed" : "completed",
    content: [{ kind: "text", value: text }],
    ...(about ? aboutPatch(kind, about) : {}),
  };
}
