type Process = { pid: number; parent: number; size: number; command: string };
type Size = { real: number; charged: number };

const OF_THE_VIEW = /com\.apple\.WebKit\.(?:WebContent|GPU|Networking)/;
const KB_IN_MB = 1_024;
const IN_MB: Record<string, number> = { KB: 1 / KB_IN_MB, MB: 1, GB: KB_IN_MB };

function processes(): Process[] {
  const listed = Bun.spawnSync(["ps", "-axo", "pid=,ppid=,rss=,command="]);

  return listed.stdout
    .toString()
    .split("\n")
    .flatMap((line: string) => {
      const [, pid, parent, size, command = ""] =
        /^\s*(\d+)\s+(\d+)\s+(\d+)\s+(.*)$/.exec(line) ?? [];

      const numbers = { pid: Number(pid), parent: Number(parent), size: Number(size) };

      return pid === undefined ? [] : [{ ...numbers, command }];
    });
}

export function processesNow(): Set<number> {
  return new Set(processes().map(({ pid }) => pid));
}

export function viewsSince(before: Set<number>): Set<number> {
  const now = processes().filter(({ command }) => OF_THE_VIEW.test(command));

  return new Set(now.map(({ pid }) => pid).filter((pid) => !before.has(pid)));
}

function isBelow(all: Map<number, Process>, { pid }: Process, top: number): boolean {
  for (let at = all.get(pid); at; at = all.get(at.parent)) {
    if (at.pid === top) {
      return true;
    }
  }

  return false;
}

function chargedTo(pid: number): number {
  const told = Bun.spawnSync(["footprint", "-p", String(pid)]).stdout.toString();
  const [, size, unit = ""] = /phys_footprint: (\d+) (KB|MB|GB)/.exec(told) ?? [];

  if (size === undefined) {
    throw new Error(`footprint says nothing of process ${pid}`);
  }

  return Number(size) * (IN_MB[unit] ?? 0);
}

export function memoryOf(top: number, views: Set<number>): Size {
  const all = new Map(processes().map((one) => [one.pid, one]));
  const own = [...all.values()].filter((one) => views.has(one.pid) || isBelow(all, one, top));
  const real = own.reduce((total, { size }) => total + size, 0) / KB_IN_MB;
  const charged = own.reduce((total, { pid }) => total + chargedTo(pid), 0);

  return { real: Math.round(real), charged: Math.round(charged) };
}
