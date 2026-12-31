import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import type { FileRules } from "../../../workers/types";
import { EditRules } from "./edit-rules";
import { ownFolder, realPath, spelled } from "./places";

type Test = (path: string) => boolean;
type Known = { rules: EditRules; problem?: never } | { rules?: never; problem: string };

const UNKNOWN = "Harness could not read the user's permission rules for files.";

function isEmpty(file: string): boolean {
  try {
    const text = readFileSync(file, "utf8").trim();

    return text === "" || /^\{\s*\}$/.test(text);
  } catch {
    return false;
  }
}

export function droppedFile({ loaded }: EditRules, session: string): string | undefined {
  const known = new Set(loaded?.map(realPath));

  const files = [
    join(ownFolder(), "settings.json"),
    join(session, ".claude", "settings.json"),
    join(session, ".claude", "settings.local.json"),
  ];

  const file =
    loaded && files.find((one) => existsSync(one) && !known.has(realPath(one)) && !isEmpty(one));

  return file && `${UNKNOWN} ${file} is not a valid settings file.`;
}

export async function rulesFor(session: string, cwd: string): Promise<Known> {
  try {
    const rules = await EditRules.read({ folder: session, cwd });
    const problem = rules.isPartial ? UNKNOWN : droppedFile(rules, session);

    return problem === undefined ? { rules } : { problem };
  } catch {
    return { problem: UNKNOWN };
  }
}

function either(cwd: string, test: Test | undefined): Test | undefined {
  return test && ((path) => spelled(cwd, path).some(test));
}

export async function fileRulesFor(session: string, cwd: string): Promise<FileRules> {
  const { rules, problem } = await rulesFor(session, cwd);

  if (!rules) {
    return { problem };
  }

  const read = either(cwd, rules.readDenials());
  const edit = either(cwd, rules.denials(["Read", "Edit"]));
  const isClosedToNew = rules.deniesNew();

  const deniesChange: Test = (path) =>
    Boolean(edit?.(path)) || (isClosedToNew && !existsSync(path));

  const change = edit || isClosedToNew ? deniesChange : undefined;

  return { ...(read ? { read } : {}), ...(change ? { change } : {}) };
}
