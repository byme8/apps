import { resolve } from "node:path";

import type { Ask, FileDiff } from "../../protocol";
import { type SymbolChange, changedPaths } from "../../symbols";
import { decided } from "./edit-decision";
import { EditRules } from "./edit-rules";
import { droppedFile } from "./file-rules";
import { spelled } from "./places";
import { pathsIn } from "./unread";

export const UNCHECKED_EDIT =
  "Nothing was written: Harness could not check the permission for this edit.";

const UNREAD =
  "Nothing was written: the user's permission rules forbid reading this file. Do not try " +
  "another way.";

type Given = { ask: Ask; session: string; folder: string; mode: string | undefined };

export type CheckedEdit =
  | { answer: "deny"; reason: string | undefined }
  | { answer: "allow" | "ask" | "pass"; files: FileDiff[]; offersAlways: boolean };

function namesUnread(rules: EditRules, folder: string, changes: SymbolChange[]): boolean {
  const isUnread = rules.readDenials();

  if (!isUnread) {
    return false;
  }

  const paths = pathsIn(changes).flatMap((path) => spelled(folder, path));

  return paths.some(isUnread);
}

export async function checkedEdit(
  { ask, session, folder, mode }: Given,
  changes: SymbolChange[],
): Promise<CheckedEdit> {
  const rules = await EditRules.read({ folder: session, cwd: folder });
  const problem = droppedFile(rules, session);

  if (problem !== undefined) {
    return { answer: "deny", reason: `Nothing was written: ${problem}` };
  }

  if (namesUnread(rules, folder, changes)) {
    return { answer: "deny", reason: UNREAD };
  }

  const plan = await ask.call({ kind: "planEdit", folder, changes });
  const { files = [] } = plan;

  if (plan.failed || files.length === 0) {
    return { answer: "deny", reason: plan.text || UNCHECKED_EDIT };
  }

  const named = changedPaths(changes).map((path) => resolve(folder, path));
  const { answer, reason, offersAlways = false } = decided({ mode, named, files, rules });

  return answer === "deny" ? { answer, reason } : { answer, files, offersAlways };
}
