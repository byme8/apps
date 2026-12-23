import assert from "node:assert/strict";
import { test } from "node:test";

import { dataOf } from "./support/client";
import { open, say, inRoom } from "./support/room";

const THREADS = [11, 12, 13];
const WORDS = ["alpha", "beta", "gamma"];

test("a turn sends its updates in order and ends with turnEnded", async () => {
  // TEST_POINT: the app builds the conversation from the updates, so their order is the contract
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "reply");

    const ended = await room.client.idle(1);
    const events = room.client.eventsOf(1).map(({ event }) => event);

    assert.deepEqual(dataOf(ended, "turnEnded"), { reason: "endTurn" });
    assert.ok(room.client.afterEnd(1).every((event) => event === "title"));
    assert.equal(events.filter((event) => event === "turnEnded").length, 1);
    assert.ok(events.indexOf("text") < events.indexOf("turnEnded"));
  });
});

test("the updates of the first events name the session and its commands", async () => {
  // TEST_POINT: a new thread shows the agent's options and commands before the first prompt
  await inRoom(async (room) => {
    const opened = await room.client.call("create", {
      thread: 2,
      harness: "fake",
      folder: room.folder,
    });

    const { session, options } = opened as { session: string; options: unknown[] };

    assert.ok(session.length > 0);
    assert.ok(options.length > 0);

    const commands = await room.client.next(2, "commands");

    assert.ok(dataOf(commands, "commands").some(({ name }) => name === "play"));
  });
});

test("three threads that work at once never mix their updates (R2)", async () => {
  // TEST_POINT: R2, replies of working threads must reach their own thread only
  await inRoom(async (room) => {
    for (const thread of THREADS) {
      await open(room, thread);
    }

    for (const [at, thread] of THREADS.entries()) {
      await say(room, thread, WORDS[at] ?? "");
    }

    const asked = await Promise.all(
      THREADS.map((thread) => room.client.next(thread, "permission")),
    );

    assert.equal(new Set(asked.map(({ thread }) => thread)).size, 3);

    for (const heard of [...asked].reverse()) {
      const { request } = dataOf(heard, "permission");

      await room.client.call("answer", { thread: heard.thread, request, choice: "allow" });
    }

    await Promise.all(THREADS.map((thread) => room.client.idle(thread)));

    for (const [at, thread] of THREADS.entries()) {
      const texts = room.client.eventsOf(thread).flatMap((heard) => {
        return heard.event === "text" ? [heard.data.text] : [];
      });

      assert.deepEqual(texts.join(""), `${WORDS[at]} begins.${WORDS[at]} ends.`);
    }
  });
});
