import { readFileSync, statSync } from "node:fs";
import { resolve } from "node:path";

import type { FileDiff } from "../../../protocol";
import { type Fields, type ToolUse, fieldsOf, text } from "../fields";

const MAX_FILE_BYTES = 2 * 1024 * 1024;

type Replacement = { from: string; to: string; all: boolean };
type Edit = Replacement & { path: string; file: string | undefined };
type Write = { path: string; old: string | undefined; content: string };

function contentOf(path: string): string | undefined {
  try {
    const isShort = statSync(path).size <= MAX_FILE_BYTES;

    return isShort ? readFileSync(path, "utf8") : undefined;
  } catch {
    return undefined;
  }
}

function exists(path: string): boolean {
  return statSync(path, { throwIfNoEntry: false }) !== undefined;
}

function replaced(file: string, { from, to, all }: Replacement): string | undefined {
  if (from === "" || !file.includes(from)) {
    return undefined;
  }

  const parts = file.split(from);
  const places = all ? parts.length - 1 : 1;
  const length = file.length + places * (to.length - from.length);

  if (length > MAX_FILE_BYTES) {
    return undefined;
  }

  return all ? parts.join(to) : file.replace(from, () => to);
}

function isShown({ old = "", new: changed }: FileDiff): boolean {
  return Math.max(old.length, changed.length) <= MAX_FILE_BYTES;
}

function edited({ path, file, from, to, all }: Edit): FileDiff {
  if (file !== undefined) {
    const whole = replaced(file, { from, to, all });

    if (whole !== undefined) {
      return { path, old: file, new: whole };
    }
  }

  if (from === "") {
    return { path, new: to };
  }

  return { path, old: from, new: to };
}

function written({ path, old, content }: Write): FileDiff {
  if (old === undefined) {
    return { path, new: content };
  }

  return { path, old, new: content };
}

function plannedEdit(path: string, input: Fields): FileDiff | undefined {
  const from = text(input.old_string);
  const to = text(input.new_string);

  if (from === undefined || to === undefined) {
    return undefined;
  }

  return edited({ path, file: contentOf(path), from, to, all: input.replace_all === true });
}

function plannedWrite(path: string, input: Fields): FileDiff | undefined {
  const content = text(input.content);

  if (content === undefined) {
    return undefined;
  }

  const old = contentOf(path);
  const isUnreadable = old === undefined && exists(path);

  return isUnreadable ? undefined : written({ path, old, content });
}

export function planned({ tool, input }: ToolUse, folder: string): FileDiff | undefined {
  const given = text(input.file_path);

  if (given === undefined) {
    return undefined;
  }

  const path = resolve(folder, given);

  switch (tool) {
    case "Edit":
      return plannedEdit(path, input);
    case "Write":
      return plannedWrite(path, input);
    default:
      return undefined;
  }
}

function appliedEdit(path: string, result: Fields): FileDiff | undefined {
  const file = text(result.originalFile);
  const from = text(result.oldString);
  const to = text(result.newString);

  if (from === undefined || to === undefined) {
    return undefined;
  }

  const lostOriginal = file === undefined && from !== "";

  if (lostOriginal) {
    return undefined;
  }

  return edited({ path, file, from, to, all: result.replaceAll === true });
}

function appliedWrite(path: string, result: Fields): FileDiff | undefined {
  const old = text(result.originalFile);
  const content = text(result.content);
  const lostOriginal = old === undefined && result.type !== "create";

  if (content === undefined || lostOriginal) {
    return undefined;
  }

  return written({ path, old, content });
}

function appliedBy(tool: string, path: string, result: Fields): FileDiff | undefined {
  switch (tool) {
    case "Edit":
      return appliedEdit(path, result);
    case "Write":
      return appliedWrite(path, result);
    default:
      return undefined;
  }
}

export function applied(tool: string, answer: unknown): FileDiff | undefined {
  const result = fieldsOf(answer);
  const path = text(result.filePath);
  const diff = path === undefined ? undefined : appliedBy(tool, path, result);

  return diff && isShown(diff) ? diff : undefined;
}
