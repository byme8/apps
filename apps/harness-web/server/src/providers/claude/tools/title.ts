import type { HarnessCall } from "../../../protocol";
import { callTitle } from "../../threads";
import { type Fields, text } from "../fields";
import { harnessKind } from "./harness";
import { READ_TOOL, SEARCH_TOOL } from "./lookup";
import { QUESTION_TOOL, questionTitle } from "./questions";

function plainName(tool: string): string {
  const [prefix, server, ...rest] = tool.split("__");
  const isFromServer = prefix === "mcp" && server && rest.length > 0;

  return isFromServer ? `${rest.join("__")} (${server})` : tool;
}

function quoted(value: unknown): string {
  return `\u201C${text(value) ?? ""}\u201D`;
}

function firstLine(value: unknown): string | undefined {
  return text(value)?.trim().split("\n", 1)[0]?.trimEnd() || undefined;
}

export function title(tool: string, input: Fields, path: string | undefined): string {
  const pattern = text(input.pattern);
  const kind = harnessKind(tool);

  if (kind) {
    return callTitle({ ...input, kind } as HarnessCall);
  }

  switch (tool) {
    case "Read":
    case "Edit":
    case "Write":
      return path ? `${tool} ${path}` : tool;
    case "NotebookEdit":
      return path ? `Edit ${path}` : "Edit a notebook";
    case "Glob":
      return pattern ? `Find ${pattern}` : "Find files";
    case "Grep":
      return pattern ? `Search for ${quoted(pattern)}` : "Search";
    case "WebFetch":
      return `Fetch ${text(input.url) ?? "a page"}`;
    case "WebSearch":
      return input.query ? `Search the web for ${quoted(input.query)}` : "Search the web";
    case "Skill":
      return `Use the skill ${text(input.skill) ?? ""}`.trimEnd();
    case "EnterPlanMode":
      return "Start planning";
    case "ExitPlanMode":
      return "Carry out this plan";
    case QUESTION_TOOL:
      return questionTitle(input);
    case SEARCH_TOOL:
      return `Search the conversation for ${quoted(input.words)}`;
    case READ_TOOL:
      return `Read the conversation from entry ${String(input.position ?? "")}`.trimEnd();
    default:
      return firstLine(input.command) ?? text(input.description) ?? plainName(tool);
  }
}
