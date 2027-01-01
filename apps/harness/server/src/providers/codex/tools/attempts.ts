import { resolve } from "node:path";

import type { ToolPatch } from "../../../protocol";
import { patchedPaths } from "../symbols/patches";
import { commandLook, filesLook, mcpLook } from "./looks";

type Attempt = { tool: string; given: unknown; folder: string };
type Look = Pick<ToolPatch, "title" | "kind" | "input" | "paths">;

const PATCH = "apply_patch";
const OF_SERVER = /^mcp__(.+?)__(.+)$/;

export function attemptLook({ tool, given, folder }: Attempt): Look {
  const [, server, name] = OF_SERVER.exec(tool) ?? [];

  if (server !== undefined && name !== undefined) {
    return mcpLook(server, name, given);
  }

  const text = String(given ?? "");

  if (tool !== PATCH) {
    return commandLook({ command: text }, folder);
  }

  const paths = patchedPaths(text).map((path) => resolve(folder, path));

  return { ...filesLook(paths, folder), input: [{ kind: "fields", value: text }] };
}
