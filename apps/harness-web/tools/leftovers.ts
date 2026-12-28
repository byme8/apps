import { alive, familyOf, type Process } from "./family";

const LONGEST_MS = 5_000;
const LOOK_AGAIN_MS = 100;

function print({ pid, command }: Process): void {
  console.log(`  ${pid}  ${command}`);
}

const pid = Number(process.argv[2]);

if (!Number.isInteger(pid) || pid <= 1) {
  console.error("usage: bun tools/leftovers.ts <pid of Harness>");
  process.exit(2);
}

const family = familyOf(pid);

if (family.length === 0) {
  console.error(`no process ${pid}`);
  process.exit(2);
}

console.log(`${family.length} processes. Now quit or kill Harness.`);
family.forEach(print);

const known = new Map(family.map((member) => [member.pid, member]));

while (alive(pid)) {
  familyOf(pid).forEach((member) => known.set(member.pid, member));
  await Bun.sleep(LOOK_AGAIN_MS);
}

const end = Date.now() + LONGEST_MS;
let left = [...known.values()].filter((member) => alive(member.pid, member.command));

while (left.length > 0 && Date.now() < end) {
  await Bun.sleep(LOOK_AGAIN_MS);
  left = left.filter((member) => alive(member.pid, member.command));
}

console.log(`${known.size} processes were there, ${left.length} are left`);
left.forEach(print);
process.exit(left.length === 0 ? 0 : 1);
