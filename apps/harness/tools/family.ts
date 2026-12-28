export type Process = { pid: number; parent: number; command: string };

function listed(): Process[] {
  const said = Bun.spawnSync(["ps", "-axo", "pid=,ppid=,comm="], { stdin: "ignore" });

  return said.stdout
    .toString()
    .split("\n")
    .flatMap((line) => {
      const [, pid, parent, command = ""] = /^\s*(\d+)\s+(\d+)\s+(.*)$/.exec(line) ?? [];

      return pid && parent ? [{ pid: Number(pid), parent: Number(parent), command }] : [];
    });
}

export function familyOf(pid: number): Process[] {
  const all = listed();
  const family = all.filter((process) => process.pid === pid);

  for (const { pid: parent } of family) {
    family.push(...all.filter((process) => process.parent === parent && process.pid !== pid));
  }

  return family;
}

export function alive(pid: number, command?: string): boolean {
  return listed().some(
    (process) => process.pid === pid && (command === undefined || process.command === command),
  );
}
