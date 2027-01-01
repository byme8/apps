import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  realpathSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, before, describe, test } from "node:test";
import { checkCommand } from "../../src/workers/laws/guard";
import type { Indexed, Sources } from "../../src/workers/types";

const base = realpathSync(mkdtempSync(join(tmpdir(), "worker-indexed-")));
const root = join(base, "project");
const policy = { ruleFiles: [], ownFolders: [], closed: [], fileRules: {} };

const inside = (path: string): number => {
  if (!statSync(path).isDirectory()) {
    return Number(/\.(?:rs|[mc]?ts|tsx)$/.test(path));
  }

  return readdirSync(path).reduce((sum, name) => sum + inside(join(path, name)), 0);
};

const sources: Sources = {
  indexed: async (paths) =>
    paths.flatMap((path, at): Indexed[] => {
      const count = existsSync(path) ? inside(path) : 0;
      const isFile = count > 0 && !statSync(path).isDirectory();

      return count ? [{ at, address: path, inside: isFile ? 0 : count }] : [];
    }),
  keep: async () => {},
  compare: async () => ({ files: [], leftOut: 0 }),
};

before(() => {
  for (const file of ["src/a.ts", "crates/one/lib.rs", "docs/a.md", "README.md", "../other/c.ts"]) {
    mkdirSync(dirname(join(root, file)), { recursive: true });
    writeFileSync(join(root, file), "foo\n");
  }

  spawnSync("git", ["init", "-q"], { cwd: root });
  spawnSync("git", ["add", "."], { cwd: root });
});

after(() => rmSync(base, { recursive: true, force: true }));

const verdict = (command: string, isOn = true) =>
  checkCommand(command, {
    cwd: root,
    project: root,
    work: root,
    policy,
    ...(isOn ? { sources } : {}),
  }).then(
    () => "pass",
    ({ name, message }: Error) => (name === "Refused" ? message : `crashed: ${message}`),
  );

const HALTED = /^\[RULE-indexed-file\] .+ and the run was stopped\./;
const SEARCH = /^\[RULE-indexed-file\] This search prints .+it holds \d+ indexed source files?, /;
const UNKNOWN = /^\[RULE-indexed-file\] .+Harness cannot say whether/;

const refused: [RegExp, string[]][] = [
  [
    HALTED,
    [
      "sort src/a.ts",
      "echo $'it\\'s'; sort src/a.ts",
      "bash -c 'sort src/*.ts'",
      "rm ../other/c.ts",
      "mv ../other/c.ts src/c.ts",
      "mv src/a.ts ../other/",
      "mv README.md src/a.ts",
      "unlink src/a.ts",
      "cp README.md src/{a,b}.ts",
    ],
  ],
  [
    SEARCH,
    [
      "rg foo crates/*",
      "grep -rn foo *",
      'rg "" {src,docs}',
      "rg -L foo src",
      "ls | grep -r foo",
      "git grep -n \"\" -- '*.ts'",
      "git grep -n foo HEAD",
      "git grep --untracked foo -- '*.ts'",
      "rg foo -g '*.{md,ts}'",
      "rg foo -g '!*.md'",
      "rg foo -t ts",
      "grep -rn foo --exclude=x --include='*.md' .",
    ],
  ],
  [
    UNKNOWN,
    [
      'for f in src/*; do sort "$f"; done',
      "ls src | xargs sort",
      "ls src | xargs -I% bash -c 'sort src/%'",
      'eval "$X"',
      "$X src/a.ts",
      "${X:-/usr/bin/sort} src/a.ts",
      "git $X src/a.ts",
      'eval "cd src"; sort a.ts',
      `sort ${"{a,b}".repeat(11)}`,
    ],
  ],
];

const passed = [
  "rg foo docs/*",
  "rg foo -g '*.md'",
  "rg foo -t md",
  "grep -rn foo --include='*.md' .",
  "git grep -n foo -- '*.md'",
  "rg -l foo src",
  'rg "xargs -n" README.md',
  "diff <(git log -1 --format=%H) <(git rev-parse HEAD)",
  "$(npm bin)/tsc --noEmit",
  "(cd docs && ls)",
  "case x in a) make;; $X) make;; esac",
  "git show $REV",
  "git diff --stat && git add src/a.ts",
  "git mv src/a.ts src/b.ts",
  "rm src/a.ts",
  "rm -rf crates/one",
  "mv src/a.ts src/b.ts",
  "mv crates/* libs/",
  "bunx prettier --write 'src/**/*.ts'",
  "cargo build && bun test src/a.ts",
];

for (const [reason, commands] of refused) {
  describe(String(reason), () => {
    for (const command of commands) {
      test(command, async () => assert.match(await verdict(command), reason));
    }
  });
}

describe("passes", () => {
  for (const command of passed) {
    test(command, async () => assert.equal(await verdict(command), "pass"));
  }

  test("everything where the symbol tools are off", async () =>
    assert.equal(await verdict("rg foo crates/*", false), "pass"));
});
