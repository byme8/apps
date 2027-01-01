import { execFile } from "node:child_process";
import { lstatSync } from "node:fs";
import { basename, dirname } from "node:path";

import type { ResolvedSettings } from "@anthropic-ai/claude-agent-sdk";

export type Source = ResolvedSettings["sources"][number];

function isTracked(path: string): Promise<boolean> {
  const args = ["ls-files", "--error-unmatch", "--", basename(path)];

  return new Promise((done) => {
    execFile("git", args, { cwd: dirname(path), windowsHide: true }, (error) => {
      done(!error || typeof error.code === "string");
    });
  });
}

export async function maySettle({ source, path }: Source): Promise<boolean> {
  if (source === "project") {
    return false;
  }

  if (source !== "local" || path === undefined) {
    return true;
  }

  return !lstatSync(dirname(path)).isSymbolicLink() && !(await isTracked(path));
}
