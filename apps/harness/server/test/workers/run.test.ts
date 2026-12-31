import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { outputPart } from "../../src/workers/output/part";
import { startRun } from "../../src/workers/run";
import { prepare } from "../../src/workers/script";
import type { RunEvent } from "../../src/workers/types";

const root = realpathSync(mkdtempSync(join(tmpdir(), "worker-run-")));
const cwd = join(root, "project");
const policy = { ruleFiles: [], ownFolders: [], closed: [], fileRules: {} };
const own = { HOME: process.env.HOME, HARNESS_DATA_DIR: process.env.HARNESS_DATA_DIR };

before(() => {
  mkdirSync(cwd);
  Object.assign(process.env, { HOME: root, HARNESS_DATA_DIR: join(root, "data") });
});

after(() => {
  for (const [name, value] of Object.entries(own)) {
    if (value === undefined) {
      delete process.env[name];
    } else {
      process.env[name] = value;
    }
  }

  rmSync(root, { recursive: true, force: true });
});

const pause = (ms: number) => new Promise((done) => setTimeout(done, ms));

async function ran(id: string, script: string) {
  const files = join(root, "data", id);
  const events: RunEvent[] = [];
  const onEvents = (some: RunEvent[]) => void events.push(...some);
  const run = startRun(await prepare(script), { id, cwd, files, policy, onEvents });
  const ended = await run.ended;

  return { ...ended, events, files };
}

const isAlive = (pid: number) => {
  try {
    return process.kill(pid, 0);
  } catch {
    return false;
  }
};

const LATE = `$|=1; print "pid $$\\n"; select(undef,undef,undef,0.6);
  print "late\\n"; select(undef,undef,undef,20)`;

test("sh returns while a child in the background goes on, and the run ends the child", async () => {
  const { report, state, events, files } = await ran(
    "background",
    `await write("late.pl", ${JSON.stringify(LATE)});
    const { text } = await sh("perl late.pl & echo started");
    await new Promise((done) => setTimeout(done, 1200));
    return text;`,
  );

  assert.equal(state, "ok", report);

  const output = readFileSync(join(files, "1.log"), "utf8");
  const pid = Number(/pid (\d+)/.exec(output)?.[1]);
  const end = events.find(({ type }) => type === "command.end");

  assert.ok(end?.type === "command.end" && end.ms < 1000, JSON.stringify(end));
  assert.match(output, /late/);
  assert.match(report, /started/);
  assert.doesNotMatch(report, /late/);
  assert.equal(isAlive(pid), false);
  assert.equal(events.at(-1)?.type, "end");
});

test("a child that left the group holds neither its command's timeout nor the end", async () => {
  const { events, files, state } = await ran(
    "left",
    `await write("left.pl", \`use POSIX; if (!fork) { setsid(); $|=1; print "pid $$\\\\n";
      for (1..30) { select(undef,undef,undef,0.1); print "tick\\\\n" } exit } wait\`);
    await sh("perl left.pl", { timeout: 300, allowFail: true });`,
  );

  const count = events.length;
  const pid = Number(/pid (\d+)/.exec(readFileSync(join(files, "1.log"), "utf8"))?.[1]);

  try {
    assert.equal(state, "failed");
    assert.equal(events.at(-1)?.type, "end");
    await pause(400);
    assert.equal(events.length, count);
  } finally {
    if (isAlive(pid)) {
      process.kill(pid, "SIGKILL");
    }
  }
});

test("sh waits for a filter behind >(…), and its timeout still holds", async () => {
  const { report, state } = await ran(
    "filter",
    `await write("slow.pl", 'select(undef,undef,undef,0.7); print "filtered: $_" while <STDIN>');
    const { text } = await sh("echo hi > >(perl slow.pl)");
    const began = Date.now();
    await sh("echo hi > >(perl slow.pl)", { timeout: 50 }).catch(log);
    return [text, Date.now() - began < 650];`,
  );

  assert.equal(state, "ok", report);
  assert.match(report, /filtered: hi/);
  assert.match(report, /was ended after 50 ms/);
  assert.match(report, /true/);
});

test("a timeout ends with the shell, not with output that is still open", async () => {
  const { report, state } = await ran(
    "timeout",
    `await write("wait.pl", '$|=1; for (1..20) { print "x"; select(undef,undef,undef,0.05) }');
    return (await sh("perl wait.pl & echo started", { timeout: 300 })).code;`,
  );

  assert.equal(state, "ok", report);
});

test("what a script says reaches the core in the types it reads", async () => {
  const { events } = await ran(
    "types",
    `progress("3", 10); progress(1, NaN, 1); log("\\ud83d", { a: 1 }); await sh("true", null);`,
  );

  const told = events.flatMap((event) => (event.type === "progress" ? [event] : []));
  const said = events.flatMap((event) => (event.type === "log" ? [event.text] : []));

  assert.deepEqual(
    told.map(({ done, total, label }) => [done, total, label]),
    [
      [3, 10, undefined],
      [1, 0, "1"],
    ],
  );

  assert.deepEqual(said, ['\ufffd {\n  "a": 1\n}']);
});

test("a script removes its own file in dir", async () => {
  const { state, report, files } = await ran(
    "own",
    `const file = path.join(dir, "it's.txt"); await write(file, "x"); await remove(file);`,
  );

  assert.equal(state, "ok", report);
  assert.equal(existsSync(join(files, "it's.txt")), false);
});

test("a report keeps to its limit, and run_output gives the rest in parts", async () => {
  const { state, report, files } = await ran(
    "long",
    `await write("long.pl", 'print "line $_\\\\n" for 1..2000; print "error: here\\\\n"; exit 3');
    log("x".repeat(3000));
    await step("build", () => sh("perl long.pl"));`,
  );

  assert.equal(state, "failed");
  assert.ok(report.length <= 1000, String(report.length));
  assert.match(report, /build .+failed/);
  assert.match(report, /error: here\ncommand 1: 18,905 characters, the end shown/);

  const first = outputPart(files, 1, {});
  const next = Number(/go on with from: (\d+)/.exec(first.text)?.[1]);

  assert.ok(first.text.length <= 4000);
  assert.match(first.text, /\nline 1\n/);

  const last = /line (\d+)\n?$/.exec(first.text)?.[1];

  assert.match(
    outputPart(files, 1, { from: next }).text,
    new RegExp(`\nline ${Number(last) + 1}\n`),
  );

  assert.match(outputPart(files, 1, { around: "ERROR" }).text, /1 match.+\n[\s\S]*error: here/);
  assert.match(outputPart(files, 1, { around: "nowhere" }).text, /do not occur/);
  assert.equal(outputPart(files, 2, {}).failed, true);
});
