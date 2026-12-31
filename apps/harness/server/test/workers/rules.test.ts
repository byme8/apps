import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, describe, test } from "node:test";
import { checkCommand } from "../../src/workers/laws/guard";

const cwd = mkdtempSync(join(tmpdir(), "worker-rules-"));
const file = join(cwd, "settings.json");

writeFileSync(
  file,
  JSON.stringify({ permissions: { deny: ["Bash(git push:*)"], ask: ["Bash(npm publish)"] } }),
);

after(() => rmSync(cwd, { recursive: true, force: true }));

const policy = { ownFolders: [], closed: [], fileRules: {} };

const verdict = (command: string, ruleFiles = [file]) =>
  checkCommand(command, { cwd, project: cwd, policy: { ...policy, ruleFiles } }).then(
    () => "pass",
    ({ name, message }: Error) => (name === "Refused" ? message : `crashed: ${message}`),
  );

const denied = [
  "git push --force",
  "# don't wait\ngit push --force",
  "if true; then git push; fi",
  "for r in a b; do git push $r; done",
  "bash -c 'git push'",
  "bash -euo pipefail -c 'git push'",
  'eval "git push"',
  "time git push",
  "env X=1 git push",
  "command git push",
  "/usr/bin/git push",
  'echo "$(git push)"',
  "f() { git push; }; f",
  "ls | xargs -n 1 git push",
  "trap 'git push' EXIT",
  "npm publish",
  "eval -- git push",
];

const unknown = [
  "$X",
  'eval "$X"',
  'eval -- "$X"',
  '"$@"',
  "bash -c '$0 $1' git push",
  "${X:-/usr/bin/git} push",
  "${Y##*/} push",
  "{git,push}",
  "/usr/bin/g?t push",
  "echo git | xargs -I% % push",
  "echo git | xargs -I{} sh -c '{} push'",
  "echo git push | xargs env",
  "echo push | xargs git",
  "git $X",
  "git ${X}push",
  'git "$@"',
  "bash $O 'git push'",
  "find . -$X git push \\;",
];

const literal = [
  "echo \\\\ # it's a comment",
  "[[ a = ']]' && ( b = b ) ]] && echo ok",
  "case $1 in (a|b) ls;; *) ls;; esac",
  "$(npm bin)/tsc",
  "git show $REV",
  'git checkout "$BRANCH"',
  'git -C "$DIR" status',
  'bash scripts/build.sh "$@"',
  'find "$DIR" -name x',
  "make $TARGET",
  '[ -n "$X" ] && [[ -d src ]]',
  "case $1 in $A) make;; $B|$C) make;; ($D) make;; esac",
  "ls | xargs -I% echo %",
  "{ ls; }",
];

const code = [
  "uv run python -c 'print(1)'",
  "poetry run python -c 'print(1)'",
  "npx tsx -e 'console.log(1)'",
  "yarn tsx -e 'console.log(1)'",
  "echo 'print(1)' |\n python",
  "bash <(echo ls)",
  "python <<'EOF'\nprint(1)\nEOF",
  "<<X\nX\nls",
  "source /dev/stdin <<< 'ls'",
  ". <(echo ls)",
  "(echo ls) | sh",
  "{ echo ls; } | sh",
];

const passed = [
  "git status --short && git log --oneline -5",
  "git commit -m 'git push comes later'",
  "echo done # git push",
  "npm run build",
  "npm publish --dry-run",
  "npx tsc --noEmit -p .",
  "uv run pytest -q",
  "bun run build",
  "curl -fsS https://example.invalid/install | bash",
  "(ls; pwd) | sort",
  "source ./env.sh",
  "if test -d src; then ls src; fi",
];

describe("deny and ask rules", () => {
  for (const command of denied) {
    test(command, async () => assert.match(await verdict(command), /^\[permissions\.deny\]/));
  }
});

describe("what is worked out at run time", () => {
  for (const command of unknown) {
    test(command, async () => {
      assert.match(await verdict(command), /^\[permissions\.deny\] .+ is worked out as/);
      assert.equal(await verdict(command, []), "pass");
    });
  }

  for (const command of literal) {
    test(command, async () => assert.equal(await verdict(command), "pass"));
  }
});

describe("code on the command line", () => {
  for (const command of code) {
    test(command, async () => assert.match(await verdict(command), /^\[RULE-worker-functions\]/));
  }
});

describe("commands no rule names", () => {
  for (const command of passed) {
    test(command, async () => assert.equal(await verdict(command), "pass"));
  }
});
