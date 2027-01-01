import { isAbsolute, relative, resolve } from "node:path";

import type { ToolInput, ToolPatch } from "../../../protocol";
import { withoutShell } from "./words";

type Look = Pick<ToolPatch, "title" | "kind" | "input" | "paths">;
type Command = { command: string; cwd?: string | null | undefined };
type Host = { host: string; protocol?: string | undefined; port?: number | undefined };

export function shortened(path: string, folder: string): string {
  const inside = relative(folder, path);
  const isOutside = inside === "" || inside.startsWith("..") || isAbsolute(inside);

  return isOutside ? path : inside;
}

export function fieldsOf(fields: unknown): ToolInput[] {
  const isEmpty = typeof fields !== "object" || !fields || Object.keys(fields).length === 0;

  return isEmpty ? [] : [{ kind: "fields", value: JSON.stringify(fields, null, 2) }];
}

export function commandLook({ command, cwd }: Command, folder: string, more: object = {}): Look {
  const script = withoutShell(command);
  const isHere = !cwd || resolve(cwd) === resolve(folder);
  const fields = isHere ? more : { cwd, ...more };

  return {
    title: script.trim().split("\n", 1)[0]?.trimEnd() || "Run a command",
    kind: "execute",
    input: [{ kind: "command", value: script }, ...fieldsOf(fields)],
  };
}

export function hostLook({ host, protocol, port }: Host): Look {
  const more = { host, ...(protocol ? { protocol } : {}), ...(port ? { port } : {}) };

  return { title: `Connect to ${host}`, kind: "fetch", input: fieldsOf(more) };
}

export function mcpLook(server: string, tool: string, given: unknown): Look {
  return { title: `${tool} (${server})`, kind: "other", input: fieldsOf(given) };
}

export function filesLook(paths: string[], folder: string): Look {
  const whole = paths.map((path) => resolve(folder, path));
  const [first] = whole;
  const what = first && whole.length === 1 ? shortened(first, folder) : `${whole.length} files`;

  return {
    title: whole.length === 0 ? "Change files" : `Change ${what}`,
    kind: "edit",
    paths: whole,
  };
}
