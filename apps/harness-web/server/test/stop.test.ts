import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { test } from "node:test";

import { dataOf } from "./support/client";
import { inRoom, open, say } from "./support/room";

test("Stop ends the turn as cancelled and the thread takes the next prompt", async () => {
  // TEST_POINT: R10, Stop must never leave a thread that cannot take a prompt
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "reply @1");
    await room.client.next(1, "text");
    await room.client.call("interrupt", { thread: 1 });

    const ended = await room.client.idle(1);

    assert.deepEqual(dataOf(ended, "turnEnded"), { reason: "cancelled" });

    await say(room, 1, "reply");

    const next = await room.client.idle(1);

    assert.equal(dataOf(next, "turnEnded").reason, "endTurn");
  });
});

test("Stop with two requests open ends the turn as cancelled and goes no further", async () => {
  // TEST_POINT: R10, Stop answers every open request as cancelled, so the agent does not go on
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "permissions");
    await room.client.next(1, "permission");
    await room.client.next(1, "permission");
    await room.client.call("interrupt", { thread: 1 });

    const ended = dataOf(await room.client.idle(1), "turnEnded");
    const events = room.client.eventsOf(1);
    const said = events.flatMap((heard) => (heard.event === "text" ? [heard.data.text] : []));

    assert.equal(ended.reason, "cancelled");
    assert.ok(!said.join("").includes("both are answered"));
    assert.equal(events.filter(({ event }) => event === "permission").length, 2);
    assert.ok(room.client.afterEnd(1).every((event) => event === "title"));
  });
});

test("Stop sent right after a prompt with a picture ends that turn", async () => {
  // TEST_POINT: the picture is read before the prompt is handed over, and Stop must wait for it
  await inRoom(async (room) => {
    await open(room, 1);

    const uuid = randomUUID();
    const params = { thread: 1, message: 1, uuid, text: "reply @1", images: [room.picture] };
    const prompted = room.client.send("prompt", params);
    const stopped = room.client.send("interrupt", { thread: 1 });

    assert.equal((await prompted).error, undefined);
    assert.equal((await stopped).error, undefined);
    assert.equal(dataOf(await room.client.idle(1), "turnEnded").reason, "cancelled");
  });
});

test("Stop during a running turn takes effect at once", async () => {
  // TEST_POINT: Stop must not wait for the agent's next step
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "long slow");
    await room.client.next(1, "text");

    const stopped = await room.client.send("interrupt", { thread: 1 });

    assert.equal(stopped.error, undefined);
    assert.equal(dataOf(await room.client.idle(1), "turnEnded").reason, "cancelled");

    assert.ok(room.client.afterEnd(1).every((event) => event === "title"));
  });
});

test("a prompt while a turn runs is refused and the turn goes on", async () => {
  // TEST_POINT: one turn at a time per thread, the app queues the second message itself
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "reply @1");
    await room.client.next(1, "text");

    const second = await room.client.send("prompt", {
      thread: 1,
      message: 2,
      uuid: randomUUID(),
      text: "reply",
    });

    assert.equal(second.error?.code, "badRequest");
    await room.client.call("interrupt", { thread: 1 });
    assert.equal(dataOf(await room.client.idle(1), "turnEnded").reason, "cancelled");
  });
});
