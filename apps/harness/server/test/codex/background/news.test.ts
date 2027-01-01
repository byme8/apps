import assert from "node:assert/strict";
import { test } from "node:test";

import {
  ends,
  inBackground,
  leaveRunning,
  respond,
  saidWith,
  starts,
  wake,
  wakesAfterAWhile,
} from "../../support/codex/background";
import type { CodexRoom } from "../../support/codex/room";

const READY = "one is ready";
const LIST = "thread/backgroundTerminals/list";

async function ready(room: CodexRoom): Promise<void> {
  room.codex.answers[LIST] = () => ({ data: ["one", "two"].map((itemId) => ({ itemId })) });
  await room.open();
}

async function turnEnds(room: CodexRoom): Promise<void> {
  room.codex.endTurn();
  await room.next("turnEnded");
}

test("ends within a second make one wake, and it is told once", async () => {
  await inBackground(async (room) => {
    await ready(room);
    await leaveRunning(room, "one", "two");
    ends(room, "one");
    await room.settled();
    ends(room, "two");

    const { name, run, report } = await wake(room);

    assert.deepEqual([name, run], ["2 have ended", undefined]);
    assert.ok(report.includes(READY) && report.includes("two is ready"));
    assert.equal((await wakesAfterAWhile(room)).length, 1);
    assert.equal(await saidWith(room, "Next"), "Next");
  });
});

test("nothing wakes Codex after Stop, and the next message carries the news once", async () => {
  await inBackground(async (room) => {
    await ready(room);
    await room.say();
    starts(room, "one");
    await room.call("interrupt");
    await room.next("turnEnded");
    ends(room, "one");
    assert.deepEqual(await wakesAfterAWhile(room), []);

    const said = await saidWith(room, "Next");

    assert.ok(said.includes(READY) && said.includes("<background_work>"));
    respond(room);
    await turnEnds(room);
    assert.equal(await saidWith(room, "And now"), "And now");
    await turnEnds(room);
    assert.deepEqual(await wakesAfterAWhile(room), []);
  });
});

test("nothing wakes Codex after a failed turn, and the next message carries the news", async () => {
  await inBackground(async (room) => {
    await ready(room);
    await room.say();
    starts(room, "one");
    room.codex.endTurn("failed", { message: "Broken off", codexErrorInfo: null });
    await room.next("failed");
    ends(room, "one");
    assert.deepEqual(await wakesAfterAWhile(room), []);
    assert.ok((await saidWith(room, "Next")).includes(READY));
  });
});

function failNextTurn({ codex }: CodexRoom): void {
  const { "turn/start": usual } = codex.answers;

  codex.answers["turn/start"] = () => {
    codex.answers["turn/start"] = usual ?? (() => undefined);

    throw new Error("The turn cannot start.");
  };
}

test("news of a message whose turn did not start goes with the next one", async () => {
  await inBackground(async (room) => {
    await ready(room);
    await leaveRunning(room, "one");
    await room.call("interrupt");
    ends(room, "one");
    await room.settled();
    failNextTurn(room);
    assert.ok((await saidWith(room, "First")).includes(READY));
    await room.next("failed");
    assert.ok((await saidWith(room, "Second")).includes(READY));
  });
});

test("news that Codex has heard is not told again when a later turn does not start", async () => {
  await inBackground(async (room) => {
    await ready(room);
    await leaveRunning(room, "one");
    await room.call("interrupt");
    ends(room, "one");
    await room.settled();
    assert.ok((await saidWith(room, "First")).includes(READY));
    respond(room);
    await turnEnds(room);
    failNextTurn(room);
    assert.equal(await saidWith(room, "Second"), "Second");
    await room.next("failed");
    assert.equal(await saidWith(room, "Third"), "Third");
  });
});

test("an end during a turn is told after it, once", async () => {
  await inBackground(async (room) => {
    await ready(room);
    await leaveRunning(room, "one");
    await room.say("Meanwhile");
    ends(room, "one");
    assert.deepEqual(await wakesAfterAWhile(room), []);
    await turnEnds(room);
    assert.ok((await wake(room)).report.includes(READY));
    assert.equal((await wakesAfterAWhile(room)).length, 1);
    assert.equal(await saidWith(room, "Next"), "Next");
  });
});

test("an end that Codex heard during its turn is not told again", async () => {
  await inBackground(async (room) => {
    await ready(room);
    await leaveRunning(room, "one");
    await room.say("Meanwhile");
    ends(room, "one");
    respond(room, 2);
    await turnEnds(room);
    assert.deepEqual(await wakesAfterAWhile(room), []);
    assert.equal(await saidWith(room, "Next"), "Next");
  });
});
