import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { test } from "node:test";

import { dataOf } from "./support/client";
import { type Room, inRoom, open, say } from "./support/room";

async function steer(room: Room, message: number, text: string): Promise<void> {
  await room.client.call("steer", { thread: 1, message, uuid: randomUUID(), text });
}

async function asked(room: Room): Promise<number> {
  return dataOf(await room.client.next(1, "permission"), "permission").request;
}

async function allow(room: Room, request: number): Promise<void> {
  await room.client.call("answer", { thread: 1, request, choice: "allow" });
}

function said(room: Room): string {
  const texts = room.client.eventsOf(1).flatMap((heard) => {
    return heard.event === "text" ? [heard.data.text] : [];
  });

  return texts.join("");
}

test("a steered message that the agent read is not named in unread", async () => {
  // TEST_POINT: R16 and D20, a message the agent read stays in the conversation
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "edit");
    const request = await asked(room);

    await steer(room, 2, "please be brief");
    await allow(room, request);

    const ended = dataOf(await room.client.idle(1), "turnEnded");

    assert.equal(ended.reason, "endTurn");
    assert.equal(ended.unread, undefined);
    assert.match(said(room), /I read your message: please be brief/);
  });
});

function read(room: Room): number[] {
  return room.client.eventsOf(1).flatMap((heard) => {
    return heard.event === "read" ? [heard.data.message] : [];
  });
}

test("a steered message is told as read when the agent takes it up, not before", async () => {
  // TEST_POINT: the app shows when a steered message was delivered
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "edit");
    const request = await asked(room);

    await steer(room, 2, "please be brief");
    await steer(room, 3, "late reply");
    assert.deepEqual(read(room), []);

    await allow(room, request);
    await room.client.idle(1);
    await room.client.idle(1);

    assert.deepEqual(read(room), [2, 3]);
  });
});

test("the agent gets what stands in front of a steered message", async () => {
  // TEST_POINT: R20, group notes that changed in a turn go along with the message steered into it
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "edit");
    const request = await asked(room);
    const steered = { thread: 1, message: 2, uuid: randomUUID(), text: "go on" };

    await room.client.call("steer", { ...steered, context: "the new notes" });
    await allow(room, request);
    await room.client.idle(1);
    const heardBefore = said(room).length;

    await say(room, 1, "context");
    await room.client.idle(1);

    assert.match(said(room).slice(heardBefore), /the new notes/);
  });
});

test("Stop names exactly the steered messages the agent had not read", async () => {
  // TEST_POINT: D20, Stop returns to the queue only the messages the agent did not read
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "planmode");
    const plan = await asked(room);

    await steer(room, 2, "first thought");
    await allow(room, plan);
    await asked(room);
    await steer(room, 3, "second thought");
    await steer(room, 4, "third thought");
    await room.client.call("interrupt", { thread: 1 });

    const ended = dataOf(await room.client.idle(1), "turnEnded");

    assert.equal(ended.reason, "cancelled");
    assert.deepEqual(ended.unread, [3, 4]);
    assert.match(said(room), /I read your message: first thought/);
    assert.doesNotMatch(said(room), /second thought/);
  });
});

test("a failed turn names the steered messages that were not read", async () => {
  // TEST_POINT: R16, after a failure the unread messages go back to the queue, none is lost
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "failing");
    const request = await asked(room);

    await steer(room, 2, "one more thing");
    await allow(room, request);

    const failed = dataOf(await room.client.next(1, "failed"), "failed");

    assert.equal(failed.sessionEnded, false);
    assert.deepEqual(failed.unread, [2]);
  });
});

test("a message the agent will take up later is unread and continues the turn", async () => {
  // TEST_POINT: R16, a turn that ends normally with a late message says that it goes on
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "edit");
    const request = await asked(room);

    await steer(room, 2, "late reply");
    await allow(room, request);

    const first = dataOf(await room.client.idle(1), "turnEnded");

    assert.deepEqual(first, { reason: "endTurn", unread: [2], continues: true });

    const second = dataOf(await room.client.idle(1), "turnEnded");

    assert.equal(second.reason, "endTurn");
    assert.equal(second.unread, undefined);
  });
});

test("a message that is dropped is unread when the turn ends normally", async () => {
  // TEST_POINT: unread names a message the agent dropped, so the app gives it back to the queue
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "edit");
    const request = await asked(room);

    await steer(room, 2, "drop this");
    await allow(room, request);

    const ended = dataOf(await room.client.idle(1), "turnEnded");

    assert.deepEqual(ended, { reason: "endTurn", unread: [2] });
  });
});

test("steering without a running turn is refused with noTurn", async () => {
  // TEST_POINT: the app puts the message at the front of the queue when no turn is left
  await inRoom(async (room) => {
    await open(room, 1);

    const refused = await room.client.send("steer", {
      thread: 1,
      message: 1,
      uuid: randomUUID(),
      text: "hello",
    });

    assert.equal(refused.error?.code, "noTurn");
  });
});
