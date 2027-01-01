import assert from "node:assert/strict";
import { chmod, rm } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";

import { MIN_VERSION, readiness } from "../../src/providers/codex/find";
import { startedInTime } from "../../src/providers/waiting";
import { inFolder, withCodex, writeCodex } from "../support/codex/room";
import { withTimers } from "../support/timers";

const START_LIMIT_MS = 60_000;

async function onPath(folders: string[], body: () => Promise<void>): Promise<void> {
  const before = process.env.PATH;

  process.env.PATH = folders.join(":");

  try {
    await body();
  } finally {
    process.env.PATH = before;
  }
}

test("Codex is ready from its lowest version on, and too old before it", async () => {
  await inFolder(async (root) => {
    const path = join(root, "codex");
    const [major, minor = "0"] = MIN_VERSION.split(".");
    const older = `${major}.${Number(minor) - 1}.9`;
    const newer = `${major}.${Number(minor) + 1}.0`;

    await onPath([root], async () => {
      for (const [version, kind] of [
        [MIN_VERSION, "ready"],
        [newer, "ready"],
        [older, "tooOld"],
      ] as const) {
        await writeCodex(root, `codex-cli ${version}`);
        assert.deepEqual(await readiness(), { kind, path, version });
      }
    });
  });
});

test("a program that tells no version is unusable, with what it said", async () => {
  await inFolder(async (root) => {
    await writeCodex(root, "please update");

    await onPath([root], async () => {
      const state = await readiness();

      assert.equal(state.kind, "unusable");
      assert.match("reason" in state ? state.reason : "", /please update/);
    });
  });
});

test("without a program that can run Codex is missing", async () => {
  await inFolder(async (root) => {
    await onPath([root], async () => {
      assert.deepEqual(await readiness(), { kind: "missing" });

      await writeCodex(root, MIN_VERSION);
      await chmod(join(root, "codex"), 0o644);

      assert.deepEqual(await readiness(), { kind: "missing" });
    });
  });
});

test("no thread starts while Codex is not ready", async () => {
  await withCodex(async (room) => {
    await rm(join(room.root, "bin", "codex"));
    await assert.rejects(room.open(), { code: "notReady" });
    assert.deepEqual(room.codex.pids, []);
  });
});

test("without an account the thread asks to sign in and ends Codex", async () => {
  await withCodex(async (room) => {
    const { codex } = room;

    codex.answers["account/read"] = () => ({ account: null, requiresOpenaiAuth: true });
    await assert.rejects(room.open(), { code: "signIn" });
    await codex.until("the end of Codex", () => (codex.closed === 1 ? true : undefined));
    assert.deepEqual(codex.requests("thread/start"), []);

    codex.answers["account/read"] = () => ({ account: null, requiresOpenaiAuth: false });
    await room.open();
  });
});

test("an agent that does not start in 60 seconds is given up, with what it said", async () => {
  await withTimers(async (due) => {
    const never = new Promise<void>(() => undefined);
    const start = startedInTime(never, { agent: "Codex", detail: () => "last words" });

    due(START_LIMIT_MS);

    await assert.rejects(start, { code: "agent", detail: "last words", message: /60 seconds/ });
  });
});
