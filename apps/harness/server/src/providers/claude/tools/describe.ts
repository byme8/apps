import { isAbsolute, relative, resolve } from "node:path";

import type { ToolContent, ToolKind, ToolPatch } from "../../../protocol";
import { type Fields, type ToolUse, text } from "../fields";
import { planned } from "./diffs";
import { HARNESS_TOOLS } from "./harness";
import { givenInput } from "./input";
import { READ_TOOL, SEARCH_TOOL } from "./lookup";
import { QUESTION_TOOL, askedContent } from "./questions";
import { title } from "./title";

const KINDS: Record<string, ToolKind> = {
  Read: "read",
  ReadMcpResourceTool: "read",
  Edit: "edit",
  Write: "edit",
  NotebookEdit: "edit",
  Bash: "execute",
  PowerShell: "execute",
  Monitor: "execute",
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
  ...Object.fromEntries(HARNESS_TOOLS.map((tool) => [tool, "thread" as const])),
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

export function described(use: ToolUse, folder: string): ToolPatch {
  const { id, tool, input } = use;
  const field = pathFieldOf(input);
  const path = pathOf(field && text(input[field]), folder);
  const content = plannedContent(use, folder);
  const isOwnTool = Object.hasOwn(KINDS, tool);
  const given = givenInput(use, { content, pathField: isOwnTool ? field : undefined });

  return {
    id,
    title: title(tool, input, path && shortened(path, folder)),
    kind: KINDS[tool] ?? "other",
    status: "pending",
    paths: path ? [path] : [],
    ...(content ? { content: [content] } : {}),
    ...(given.length > 0 ? { input: given } : {}),
  };
}
