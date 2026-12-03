import { readlinkSync, realpathSync } from "node:fs";
import { basename } from "node:path";

const STOP_TIMEOUT_MS = 5000;

function canonical(path: string): string {
  try {
    return realpathSync(path);
  } catch {
    return path;
  }
}

function text(cmd: string[]): string {
  const result = Bun.spawnSync(cmd, { stdout: "pipe", stderr: "ignore" });
  return result.stdout.toString();
}

function windowsPids(exe: string): number[] {
  const name = basename(exe).replace(/\.exe$/i, "");
  const script = `(Get-Process -Name '${name}' -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq '${exe}' }).Id`;
  return text(["powershell", "-NoProfile", "-Command", script]).split(/\s+/).filter(Boolean).map(Number);
}

function executableOf(pid: number): string | undefined {
  if (process.platform === "linux") {
    try {
      return readlinkSync(`/proc/${pid}/exe`).replace(/ \(deleted\)$/, "");
    } catch {
      return undefined;
    }
  }
  const line = text(["lsof", "-a", "-p", String(pid), "-d", "txt", "-Fn"]).split("\n").find((l) => l.startsWith("n"));
  return line?.slice(1);
}

function unixPids(exe: string): number[] {
  const target = canonical(exe);
  const pids = text(["pgrep", "-x", basename(exe)]).split(/\s+/).filter(Boolean).map(Number);
  return pids.filter((pid) => {
    const path = executableOf(pid);
    return path !== undefined && canonical(path) === target;
  });
}

function alive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}

function signal(pid: number, sig: NodeJS.Signals) {
  try {
    process.kill(pid, sig);
  } catch {}
}

export function runningPids(exe: string): number[] {
  return process.platform === "win32" ? windowsPids(exe) : unixPids(exe);
}

export async function stopRunning(exe: string): Promise<number[]> {
  const pids = runningPids(exe);
  for (const pid of pids) signal(pid, "SIGTERM");
  const deadline = Date.now() + STOP_TIMEOUT_MS;
  while (pids.some(alive) && Date.now() < deadline) await Bun.sleep(50);
  for (const pid of pids.filter(alive)) signal(pid, "SIGKILL");
  return pids;
}
