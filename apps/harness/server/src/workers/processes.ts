import { type ChildProcess, spawn, spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { WORKER_FLAG } from "./child";
import type { ShellOptions } from "./types";

const LOOK_MS = 50;
const PATIENCE_MS = 2000;
const windows = process.platform === "win32";

function ownProgram(): string {
  const here = fileURLToPath(import.meta.url);

  return here.endsWith(".ts") ? join(dirname(here), "../main.ts") : here;
}

export function startWorker(files: string, program = ownProgram()): ChildProcess {
  return spawn(process.execPath, [program, WORKER_FLAG], {
    cwd: files,
    stdio: ["ignore", "ignore", "pipe", "ipc"],
    windowsHide: true,
  });
}

export function startShell(text: string, cwd: string, { env }: ShellOptions) {
  return spawn("bash", ["-c", text], {
    cwd,
    env: { ...process.env, ...env },
    stdio: ["ignore", "pipe", "pipe"],
    detached: !windows,
    windowsHide: true,
  });
}

function signal(group: number, name: NodeJS.Signals | 0): boolean {
  try {
    return process.kill(-group, name);
  } catch {
    return false;
  }
}

export const isAlive = (group: number): boolean => !windows && signal(group, 0);

export function killNow(group: number): void {
  if (windows) {
    spawnSync("taskkill", ["/T", "/F", "/PID", String(group)], { windowsHide: true });
  } else {
    signal(group, "SIGKILL");
  }
}

export async function endGroups(groups: number[]): Promise<void> {
  if (windows) {
    groups.forEach(killNow);

    return;
  }

  groups.forEach((group) => signal(group, "SIGTERM"));

  const until = Date.now() + PATIENCE_MS;

  while (groups.some(isAlive) && Date.now() < until) {
    await new Promise((resolve) => setTimeout(resolve, LOOK_MS));
  }

  groups.filter(isAlive).forEach(killNow);
}
