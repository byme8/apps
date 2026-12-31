import { isAbsolute, relative, resolve } from "node:path";

import type { FileDiff, ToolContent, ToolKind, ToolPatch } from "../../../protocol";
import { changedPaths } from "../../../symbols";
import { type Fields, type ToolUse, text } from "../fields";
import { planned } from "./diffs";
import { HARNESS_TOOLS } from "./harness";
import { givenInput } from "./input";
import { READ_TOOL, SEARCH_TOOL } from "./lookup";
import { QUESTION_TOOL, askedContent } from "./questions";
import { EDIT_TOOL } from "./symbol-edit/tool";
import { SYMBOL_TOOL_CARDS, symbolPaths } from "./symbols";
import { title } from "./title";
import { RUN_WORKER } from "./workers";
import { RUN_OUTPUT } from "./workers/run-output";

const KINDS: Record<string, ToolKind> = {
  Read: "read",
  ReadMcpResourceTool: "read",
  Edit: "edit",
  Write: "edit",
  NotebookEdit: "edit",
  Bash: "execute",
  PowerShell: "execute",
  Monitor: "execute",
  [RUN_WORKER]: "execute",
  Glob: "search",
  Grep: "search",
  WebFetch: "fetch",
  WebSearch: "fetch",
  Agent: "think",
  Task: "think",
  EnterPlanMode: "switchMode",
  ExitPlanMode: "switchMode",
  [QUESTION_TOOL]: "question",
  [SEARCH_TOOL]: "lookUp",
  [READ_TOOL]: "lookUp",
  [RUN_OUTPUT]: "lookUp",
  ...Object.fromEntries(HARNESS_TOOLS.map((tool) => [tool, "thread" as const])),
  ...SYMBOL_TOOL_CARDS,
  [EDIT_TOOL]: "edit",
};

const PATH_FIELDS = ["file_path", "notebook_path", "path"];

function pathFieldOf(input: Fields): string | undefined {
  return PATH_FIELDS.find((field) => text(input[field]) !== undefined);
}

function pathOf(given: string | undefined, folder: string): string | undefined {
  return given === undefined ? undefined : resolve(folder, given);
}

function shortened(path: string, folder: string): string {
  const inside = relative(folder, path);
  const isOutside = inside === "" || inside.startsWith("..") || isAbsolute(inside);

  return isOutside ? path : inside;
}

function writtenText({ tool, input }: ToolUse): string | undefined {
  switch (tool) {
    case "NotebookEdit":
      return text(input.new_source);
    case "ExitPlanMode":
      return text(input.plan);
    default:
      return input.command === undefined ? undefined : text(input.description);
  }
}

function plannedContent(use: ToolUse, folder: string): ToolContent | undefined {
  const diff = planned(use, folder);

  if (diff) {
    return { kind: "diff", value: diff };
  }

  const written = writtenText(use);

  return written ? { kind: "text", value: written } : askedContent(use.tool, use.input);
}

function runOf({ id, tool, input }: ToolUse): Pick<ToolPatch, "run"> {
  const name = text(input.name);
  const script = text(input.script);

  return tool === RUN_WORKER && name && script ? { run: { id, name, script } } : {};
}

function namedPaths({ tool, input }: ToolUse): string[] {
  return tool === EDIT_TOOL ? changedPaths(input.changes) : symbolPaths(tool, input);
}

export function described(use: ToolUse, folder: string, files: FileDiff[] = []): ToolPatch {
  const { id, tool, input } = use;
  const field = pathFieldOf(input);
  const path = pathOf(field && text(input[field]), folder);
  const planned = plannedContent(use, folder);
  const diffs = files.map((value): ToolContent => ({ kind: "diff", value }));
  const content = planned ? [planned] : diffs;
  const paths = path ? [path] : namedPaths(use).map((given) => resolve(folder, given));
  const isOwnTool = Object.hasOwn(KINDS, tool);
  const given = givenInput(use, { content: content[0], pathField: isOwnTool ? field : undefined });

  return {
    id,
    title: title(tool, input, path && shortened(path, folder)),
    kind: KINDS[tool] ?? "other",
    status: "pending",
    paths: files.length > 0 ? files.map((file) => file.path) : paths,
    ...(content.length > 0 ? { content } : {}),
    ...(given.length > 0 ? { input: given } : {}),
    ...runOf(use),
  };
}
