import { readFileSync } from "node:fs";
import { join } from "node:path";

import { z } from "zod";

import { RequestError } from "../../../protocol";

export const PROJECT_FILE = join(".claude", "harness.json");

const PROJECT = z.object({ tools: z.array(z.string().trim().min(1)).optional() });

function isMissing(error: unknown): boolean {
  return error instanceof Error && "code" in error && error.code === "ENOENT";
}

export function toolsOf(folder: string): string[] | undefined {
  const path = join(folder, PROJECT_FILE);

  try {
    return PROJECT.parse(JSON.parse(readFileSync(path, "utf8"))).tools;
  } catch (error) {
    if (isMissing(error)) {
      return undefined;
    }

    const detail = error instanceof Error ? error.message : "";

    throw new RequestError("agent", `The list of tools in ${path} cannot be read.`, detail);
  }
}
