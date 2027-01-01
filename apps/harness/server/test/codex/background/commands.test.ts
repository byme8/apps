import assert from "node:assert/strict";
import { test } from "node:test";

import {
  ends,
  inBackground,
  leaveRunning,
  starts,
  wake,
  wakesAfterAWhile,
} from "../../support/codex/background";
import type { CodexRoom } from "../../support/codex/room";

const TERMINATE = "thread/backgroundTerminals/terminate";
const LIST = "thread/backgroundTerminals/list";

function tasks(room: CodexRoom): Record<string, string> {
  const list = room.all("tasks").at(-1)?.list ?? [];

  return Object.fromEntries(list.map(({ id, state }) => [id, state]));
}

function keepRunning({ codex }: CodexRoom, ...ids: string[]): void {
  codex.answers[LIST] = () => ({ data: ids.map((itemId) => ({ itemId })) });
}

test("a command that goes on after its turn is listed, and its row says so", async () => {
  await inBackground(async (room) => {
    keepRunning(room, "serve");
    await room.open();
    await room.say();
    starts(room, "serve", "quick");
    ends(room, "quick");
    await room.settled();
    assert.deepEqual(room.all("tasks"), []);

    room.codex.endTurn();
    await room.next("turnEnded");

    const [task, ...more] = room.all("tasks").at(-1)?.list ?? [];

    assert.deepEqual([task?.kind, task?.name, task?.state], ["command", "./serve", "working"]);
    assert.deepEqual(more, []);

    const row = room.all("tool").findLast(({ id }) => id === "serve");

    assert.equal(row?.status, "completed");
    assert.ok(JSON.stringify(row?.content).includes("It goes on in the background."));

    ends(room, "serve");
    assert.match((await wake(room)).report, /`\.\/serve` has ended, exit code 0[^]*serve is ready/);
    assert.deepEqual(tasks(room), { serve: "done" });
  });
});

test("each background command has its own Stop, and a stopped one does not wake", async () => {
  await inBackground(async (room) => {
    const { codex } = room;

    keepRunning(room, "one", "two");

    codex.answers[TERMINATE] = () => {
      ends(room, "one");

      return { terminated: true };
    };

    await room.open();
    await leaveRunning(room, "one", "two");
    await room.call("stopTask", { task: "one" });
    await room.settled();

    assert.deepEqual(codex.requests(TERMINATE), [{ threadId: "codex-thread", processId: "p-one" }]);
    assert.deepEqual(tasks(room), { one: "stopped", two: "working" });
    assert.deepEqual(await wakesAfterAWhile(room), []);
    await assert.rejects(room.call("stopTask", { task: "one" }), { code: "badRequest" });
  });
});

test("a command that Codex could not stop stays in the list, and ends as itself", async () => {
  await inBackground(async (room) => {
    keepRunning(room, "one");
    room.codex.answers[TERMINATE] = () => ({ terminated: false });
    await room.open();
    await leaveRunning(room, "one");
    await assert.rejects(room.call("stopTask", { task: "one" }), /could not stop/);
    assert.deepEqual(tasks(room), { one: "working" });
    ends(room, "one");
    await room.settled();
    assert.deepEqual(tasks(room), { one: "done" });
  });
});

test("a command that is gone without a word is taken for ended", async () => {
  await inBackground(async (room) => {
    keepRunning(room, "other");
    await room.open();
    await leaveRunning(room, "gone");

    const { report } = await wake(room);

    assert.match(report, /has ended, and how is not known/);
    assert.ok(room.codex.requests(LIST).length >= 2);
    assert.deepEqual(tasks(room), { gone: "ended" });
  });
});
