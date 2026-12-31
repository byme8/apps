import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, describe, test } from "node:test";
import { checkWrite } from "../../src/workers/laws/guard";
import { checkLaws } from "../../src/workers/laws/laws";
import type { Policy } from "../../src/workers/types";

const home = homedir();
const temp = tmpdir();
const base = mkdtempSync(join(temp, "worker-laws-"));
const repo = join(base, "repo");

const policy: Policy = {
  ruleFiles: [],
  ownFolders: [join(home, ".claude")],
  fileRules: {},
  closed: [
    {
      path: /claude-\d+\/(?:[^\s;|&"']*\/)?scratchpad(?:\/|\b)/,
      reason: "[RULE-scratch-temp] closed",
    },
  ],
};

const git = (...args: string[]) =>
  spawnSync("git", [
    "-C",
    repo,
    "-c",
    "core.hooksPath=/dev/null",
    "-c",
    "commit.gpgsign=false",
    "-c",
    "user.name=law",
    "-c",
    "user.email=law@example.invalid",
    ...args,
  ]);

before(() => {
  mkdirSync(join(repo, "src"), { recursive: true });
  git("init", "-q");
  writeFileSync(join(repo, ".gitignore"), "ignored.txt\n");
  writeFileSync(join(repo, "tracked.txt"), "held\n");
  writeFileSync(join(repo, "src", "a b.txt"), "held\n");
  git("add", ".");
  git("commit", "-q", "-m", "fixture");
  writeFileSync(join(repo, "untracked.txt"), "not held\n");
  writeFileSync(join(repo, "ignored.txt"), "not held\n");
  symlinkSync("/usr", join(repo, "__link"));
});

after(() => rmSync(base, { recursive: true, force: true }));

const where = { cwd: repo, project: repo, policy };

const verdict = (command: string, cwd = repo) =>
  checkLaws(command, { ...where, cwd }).then(
    () => "pass",
    (e: Error) =>
      e.name === "Refused" ? /^\[(.+?)\]/.exec(e.message)![1]! : `crashed: ${e.stack}`,
  );

const refused: Record<string, string[]> = {
  "RULE-outright-denials": [
    "git clean -fd",
    "git reset --hard origin/main",
    "git checkout -- src/app.ts",
    "git restore src/app.ts",
    "git -C /repo reset --hard",
    "git.exe clean -fd",
    "git worktree remove --force ../item-42",
    "ls && git reset --hard",
    "bash -c 'git clean -fd'",
    'echo "$(git clean -fd)"',
    "sudo -u me git clean -fd",
    "# don't keep the old state\ngit reset --hard",
    "echo $'it\\'s'; git reset --hard",
    'echo "$(( $(git clean -fd) ))"',
    "echo ${x/ #/}; git clean -fd",
    "echo [[ ; git clean -fd",
    "echo `# don't`; git clean -fd",
    'echo "$(case x in x) git clean -fd;; esac)"',
    "((git clean -fd); ls)",
    "git re\\\nset --hard",
    "npx -c 'git clean -fd'",
    "echo \\ #; git clean -fd",
    "[[ ( a = a )]]; git clean -fd",
    'echo "$(for case in a; do :; done)"; git clean -fd',
    "case x in a) ls;; b) git clean -fd;; esac",
    "find . -exec git clean -fd \\;",
  ],
  "RULE-readable-command": [
    "echo 'open; ls",
    "echo $(ls",
    "[[ a = b; ls",
    "case x in a) ls",
    "echo ${x; ls",
    "bash -c 'echo \"open'",
  ],
  "RULE-scoped-search": [
    "rg -n pattern ~/",
    "find / -name foo",
    "grep -r x /usr",
    "sudo rg -n x $HOME",
    "ls /usr/",
    "rg -e / /",
    "grep -m 1 x /",
  ],
  "RULE-scratch-temp": [
    "echo hi > /x/claude-123/scratchpad/a.txt",
    "cat /private/tmp/claude-501/proj/id/scratchpad/a",
  ],
  "RULE-no-polling-loop": [
    "while true; do curl -s localhost:8080/health; sleep 30; done",
    "while :\ndo\n  gh run view 1\n  sleep 10\ndone",
    "until test -f done.flag; do sleep 5; done",
    "for ((;;)); do date; sleep 1; done",
    "bash -c 'while true; do sleep 30; done'",
    "watch -n 5 kubectl get pods",
  ],
  "RULE-no-sleep": [
    "sleep 5",
    "# don't wait\nsleep 60",
    "uv run python -c 'import time; time.sleep(5)'",
    "make build && sleep 30 && curl x",
    "for i in $(seq 1 58); do grep -q DONE log && break; sleep 10; done",
    "bash -c 'sleep 5'",
    "/usr/bin/sleep 1",
    "timeout 300 npm test",
    "python -c 'import time; time.sleep(5)'",
    "bun -e 'await Bun.sleep(5000)'",
  ],
  "RULE-dedicated-rm": [
    "rm -rf $TMPDIR",
    'rm -rf "${TMPDIR}/"',
    `rm -rf ${temp}`,
    "rm -rf /tmp",
    "rm -rf /tmp/",
    "rm -rf /private/tmp",
    "rm -rf ~/.claude",
    "rm -rf $HOME/.claude/",
    "rm -rf ~",
    "rm -rf ~/",
    "rm -rf ~/*",
    "rm -rf /",
    "rm -rf /*",
    "rm -rf /usr/local",
    "rm -rf /users",
    "rm /etc/__probe.ts",
    "rm -rf ..",
    "rm -rf .",
    "rm foo.txt && ls",
    "rm *.tmp",
    "rm $UNSET/x",
    'rm -rf "$(pwd)"',
    "find . -name '*.tmp' -delete",
    "find . -exec rm {} +",
    "ls | xargs rm",
    "ls | xargs -n 1 rm",
    "bash -c 'rm -rf ~'",
    "eval rm -rf ~",
    "cd / && rm -rf usr",
    "if true; then rm tracked.txt; fi",
    "sudo rm tracked.txt",
    "rm -rf __link/",
    "# don't keep it\nrm -rf ~/Documents",
    "git worktree remove /opt/other-tree",
    `rm ${temp}/ok.txt ~/notes.txt`,
  ],
  "RULE-worktree-rm": [
    "rm untracked.txt",
    "rm ignored.txt",
    "FOO=1 rm untracked.txt",
    "rm -rf .git",
    "rm .git/config",
    "rm tracked.txt untracked.txt",
  ],
};

const passed = [
  "git restore --staged src/app.ts",
  "git worktree remove ./item-42",
  "rg -n 'a|git clean|b' x.mjs",
  "rg -n pattern ./docs",
  "rm __probe.ts",
  "rm -rf __link",
  `rm ${temp}/junk.txt`,
  "rm $TMPDIR/junk.txt",
  'rm -f "${TMPDIR}/junk.txt"',
  "rm /tmp/junk.txt",
  "rm ~/.claude/junk.txt",
  "rm tracked.txt",
  "rm 'src/a b.txt'",
  "FOO=1 rm __probe.ts",
  "bun run build",
  "swift build > /tmp/build.log 2>&1",
  "cmd | tee /dev/null",
  'rg -n "sleep|timeout" src',
  "git commit -m 'drop the sleep; use timeout flag'",
  "go test -timeout 30s ./...",
  "cargo test no_sleep_guard",
  "for f in *.txt; do echo $f; done",
  "cat list | while read line; do echo $line; done",
  "echo 'rm -rf ~'",
  "git rm --cached x",
  "ls | xargs grep rm",
  'rg -F "/" src',
  'rg -c "time.sleep(" src',
  'rg -e "Bun.sleep(" src',
  "echo it\\'s fine # git clean -fd",
  "echo 'a # b'; [[ -d src && -f x ]] && echo $((1 << 2))",
];

for (const [rule, commands] of Object.entries(refused)) {
  describe(rule, () => {
    for (const command of commands) {
      test(command, async () => assert.equal(await verdict(command), rule));
    }
  });
}

describe("passes", () => {
  for (const command of passed) {
    test(command, async () => assert.equal(await verdict(command), "pass"));
  }

  test("a relative path in the temp folder", async () =>
    assert.equal(await verdict("rm notes.txt", temp), "pass"));
});

describe("the run's own folder", () => {
  const folder = "/opt/__no-such-data/run-1";
  const remove = (path: string) => checkLaws(`rm -rf '${path}'`, { ...where, folder });

  test("what the script made in it can go", () => remove(join(folder, "part.txt")));

  test("the folder and its neighbours stay", async () => {
    await assert.rejects(remove(folder), /RULE-dedicated-rm/);
    await assert.rejects(remove(`${folder}0/part.txt`), /RULE-dedicated-rm/);
  });
});

test("write stays inside the project and out of the scratchpad", () => {
  assert.throws(() => checkWrite(join(home, "x.txt"), [repo], policy), /RULE-worker-write/);

  assert.throws(
    () => checkWrite("/tmp/claude-1/p/scratchpad/x", [repo], policy),
    /RULE-scratch-temp/,
  );

  assert.ok(checkWrite(join(repo, "new.txt"), [repo], policy).endsWith("new.txt"));
});
