import type { About, Called, HarnessCall, ToolPatch } from "../protocol";
import { startOf } from "../text";

const TITLE_CHARS = 80;
const PLAIN_TITLE = "Start a thread";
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
    case "showPage":
    case "organiseThreads":
    case "createGroup":
    case "editGroup":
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
