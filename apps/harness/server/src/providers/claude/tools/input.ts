import type { ToolContent, ToolInput } from "../../../protocol";
import { type Fields, type ToolUse, text } from "../fields";
import { QUESTION_TOOL } from "./questions";
import { EDIT_TOOL } from "./symbol-edit/tool";
import { RUN_WORKER } from "./workers";

type Shown = { content: ToolContent | undefined; pathField: string | undefined };

const CONTENT_FIELDS: Record<string, readonly string[]> = {
  Edit: ["old_string", "new_string"],
  Write: ["content"],
  NotebookEdit: ["new_source"],
  ExitPlanMode: ["plan"],
  [QUESTION_TOOL]: ["questions"],
  [EDIT_TOOL]: ["changes"],
};

function shownFields({ tool, input }: ToolUse, { content, pathField }: Shown): Set<string> {
  const shown = new Set(pathField === undefined ? [] : [pathField]);

  for (const field of content ? (CONTENT_FIELDS[tool] ?? []) : []) {
    shown.add(field);
  }

  if (tool === RUN_WORKER) {
    shown.add("name").add("script");
  }

  if (text(input.command) !== undefined) {
    shown.add("command");

    if (content) {
      shown.add("description");
    }
  }

  if (tool === "Edit" && input.replace_all === false) {
    shown.add("replace_all");
  }

  return shown;
}

function restOf(input: Fields, shown: Set<string>): Fields {
  return Object.fromEntries(Object.entries(input).filter(([field]) => !shown.has(field)));
}

export function givenInput(use: ToolUse, shown: Shown): ToolInput[] {
  const command = text(use.input.command);
  const rest = restOf(use.input, shownFields(use, shown));
  const given: ToolInput[] = command === undefined ? [] : [{ kind: "command", value: command }];

  if (Object.keys(rest).length > 0) {
    given.push({ kind: "fields", value: JSON.stringify(rest, null, 2) });
  }

  return given;
}
