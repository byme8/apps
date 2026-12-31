import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { filesUnder } from "../../src/workers/files/listing";

const root = realpathSync(mkdtempSync(join(tmpdir(), "worker-listing-")));
const COMMIT = "1".repeat(40);
const git = (...args: string[]) => spawnSync("git", args, { cwd: root });

before(() => {
  git("init", "-q");
  mkdirSync(join(root, "sub"));
  writeFileSync(join(root, "a.txt"), "");
  git("add", "a.txt");
  git("update-index", "--add", "--cacheinfo", `160000,${COMMIT},sub`);
});

after(() => rmSync(root, { recursive: true, force: true }));

test("a submodule that is not initialised ends the listing", async () => {
  assert.equal(String(git("-C", "sub", "ls-files", "--cached", "--others").stdout), "./\n");
  assert.deepEqual(await filesUnder(root, false), [join(root, "a.txt")]);

  writeFileSync(join(root, "sub", "b.txt"), "");

  assert.deepEqual((await filesUnder(root, false)).sort(), [
    join(root, "a.txt"),
    join(root, "sub", "b.txt"),
  ]);
});

test("a listing stops with its run", async () => {
  let looks = 0;

  const checkGoing = () => {
    if (++looks > 1) {
      throw new Error("The run has ended.");
    }
  };

  await assert.rejects(filesUnder(root, false, checkGoing), /The run has ended/);
});
