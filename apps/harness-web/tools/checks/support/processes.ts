import { until } from "./threads";

function childrenOf(pid: number): number[] {
  const listed = Bun.spawnSync(["ps", "-axo", "pid=,ppid="]).stdout.toString();
  const pairs = listed.split("\n").map((line) => line.trim().split(/\s+/).map(Number));

  return pairs.flatMap(([own = 0, parent]) => (parent === pid ? [own] : []));
}

export async function helpersOf(pid: number): Promise<number[]> {
  await until(() => childrenOf(pid).length >= 2, "a server and its guard");

  return childrenOf(pid);
}

function isAlive(pid: number): boolean {
  try {
    process.kill(pid, 0);

    return true;
  } catch {
    return false;
  }
}

export async function untilGone(pids: number[]): Promise<string[]> {
  try {
    await until(() => !pids.some(isAlive), "every helper is gone");

    return [];
  } catch {
    return [`left running: ${pids.filter(isAlive).join(", ")}`];
  }
}
