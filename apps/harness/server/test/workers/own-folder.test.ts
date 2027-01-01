import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { checkLaws } from "../../src/workers/laws/laws";

const base = realpathSync(mkdtempSync(join(tmpdir(), "worker-own-")));
const work = join(base, "app");
const policy = { ruleFiles: [], ownFolders: [], closed: [], fileRules: {} };

const remove = (path: string) =>
  checkLaws(`rm -rf '${path}'`, { cwd: work, project: base, work, policy });

before(() => {
  mkdirSync(work);
  mkdirSync(join(base, "other"));
  spawnSync("git", ["init", "-q"], { cwd: base });
  spawnSync("git", ["init", "-q"], { cwd: work });
  writeFileSync(join(work, "new.txt"), "not held\n");
  writeFileSync(join(base, "other", "new.txt"), "not held\n");
});

after(() => rmSync(base, { recursive: true, force: true }));

test("what git holds no copy of can go", () => remove("new.txt"));

test("the repository and its .git stay", async () => {
  await assert.rejects(remove(".git"), /RULE-worktree-rm/);
  await assert.rejects(remove(work), /RULE-worktree-rm/);
});

test("what git holds no copy of stays outside the folder", () =>
  assert.rejects(remove(join(base, "other", "new.txt")), /RULE-worktree-rm/));
