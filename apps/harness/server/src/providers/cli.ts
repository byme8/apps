import { execFile } from "node:child_process";
import { accessSync, constants, statSync } from "node:fs";
import { delimiter, resolve } from "node:path";

import type { HarnessState } from "../protocol";

export type Cli = { program: string; minVersion: string };

const VERSION_WAIT_MS = 15_000;

function isProgram(path: string): boolean {
  try {
    accessSync(path, constants.X_OK);

    return statSync(path).isFile();
  } catch {
    return false;
  }
}

function onPath(program: string): string | undefined {
  const name = process.platform === "win32" ? `${program}.exe` : program;
  const folders = (process.env.PATH ?? "").split(delimiter).filter(Boolean);

  return folders.map((folder) => resolve(folder, name)).find(isProgram);
}

function askVersion(path: string): Promise<{ said: string; problem: string }> {
  const options = { timeout: VERSION_WAIT_MS, windowsHide: true };

  return new Promise((done) => {
    execFile(path, ["--version"], options, (error, stdout, stderr) => {
      done({ said: stdout.trim(), problem: stderr.trim() || (error?.message ?? "") });
    });
  });
}

function isOlder(version: string, than: string): boolean {
  const found = version.split(".").map(Number);
  const needed = than.split(".").map(Number);
  const at = needed.findIndex((part, i) => part !== found[i]);

  if (at < 0) {
    return false;
  }

  return (found[at] ?? 0) < (needed[at] ?? 0);
}

export async function readinessOf({ program, minVersion }: Cli): Promise<HarnessState> {
  const path = onPath(program);

  if (!path) {
    return { kind: "missing" };
  }

  const { said, problem } = await askVersion(path);
  const version = /\d+\.\d+\.\d+/.exec(said)?.[0];

  if (!version) {
    return { kind: "unusable", path, reason: `it answered "${said || problem}"` };
  }

  return { kind: isOlder(version, minVersion) ? "tooOld" : "ready", path, version };
}
