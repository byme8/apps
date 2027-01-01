import { resolve } from "node:path";

import type { HarnessCall, ToolPatch } from "../../../protocol";
import { SYMBOL_CARDS, changedPaths } from "../../../symbols";
import { type Fields, text } from "../../fields";
import { callTitle } from "../../threads";
import { EDIT, EDIT_SERVER } from "../../tools/symbols/edit";
import { LOOK_KINDS, SYMBOL_SERVER, pathsOf } from "../../tools/symbols/look";
import { RUN_OUTPUT } from "../../tools/workers/run-output";
import { outputTitle, workerTitle } from "../../tools/workers/titles";
import { RUN_WORKER, WORKER_SERVER } from "../../tools/workers/tools";
import { fieldsOf } from "./looks";

export type SourceLook = Pick<ToolPatch, "title" | "kind" | "input" | "paths" | "run">;
type Given = { id: string; server: string | undefined; tool: string; given: Fields };

export function editLook(changes: unknown, folder: string): SourceLook {
  return {
    title: callTitle({ kind: "editSymbols", changes } as HarnessCall),
    kind: "edit",
    input: [],
    paths: changedPaths(changes).map((path) => resolve(folder, path)),
  };
}

export function workerLook(id: string, given: Fields): SourceLook {
  const name = text(given.name);
  const script = text(given.script);

  return {
    title: workerTitle(given),
    kind: "execute",
    ...(name && script ? { run: { id, name, script } } : {}),
  };
}

function lookingLook(tool: string, given: Fields, folder: string): SourceLook | undefined {
  const kind = Object.hasOwn(LOOK_KINDS, tool) ? LOOK_KINDS[tool] : undefined;

  return (
    kind && {
      title: callTitle({ ...given, kind } as HarnessCall),
      kind: SYMBOL_CARDS[kind],
      input: fieldsOf(given),
      paths: pathsOf(kind, given).map((path) => resolve(folder, path)),
    }
  );
}

export function sourceLook(
  { id, server, tool, given }: Given,
  folder: string,
): SourceLook | undefined {
  if (server === SYMBOL_SERVER) {
    return lookingLook(tool, given, folder);
  }

  if (server === EDIT_SERVER && tool === EDIT) {
    return { ...editLook(given.changes, folder), input: fieldsOf(given) };
  }

  if (server === WORKER_SERVER && tool === RUN_WORKER) {
    return workerLook(id, given);
  }

  if (server === WORKER_SERVER && tool === RUN_OUTPUT) {
    return { title: outputTitle(given), kind: "lookUp", input: fieldsOf(given) };
  }

  return undefined;
}
