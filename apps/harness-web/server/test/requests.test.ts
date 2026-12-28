import assert from "node:assert/strict";
import { test } from "node:test";

import { Refused, dataOf } from "./support/client";
import { inRoom, open, say } from "./support/room";

const ANSWERS = [{ labels: ["Columns"] }, { labels: ["Sidebar"], other: "A clock" }];

function textOf(events: { event: string; data?: unknown }[]): string {
  const said = events.flatMap((heard) => {
    return heard.event === "text" ? [(heard.data as { text: string }).text] : [];
  });

  return said.join("");
}

test("two permission requests can be answered in either order", async () => {
  // TEST_POINT: stage 2, each request is answered on its own, so the order is the user's choice
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "permissions");

    const first = dataOf(await room.client.next(1, "permission"), "permission");
    const second = dataOf(await room.client.next(1, "permission"), "permission");

    await room.client.call("answer", { thread: 1, request: second.request, choice: "allow" });
    await room.client.call("answer", { thread: 1, request: first.request, choice: "allow" });

    assert.equal(dataOf(await room.client.idle(1), "turnEnded").reason, "endTurn");
    assert.match(textOf(room.client.eventsOf(1)), /both are answered/);
  });
});

test("a second answer to the same request changes nothing", async () => {
  // TEST_POINT: the user's first answer stands, a late second one must not undo it
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "edit");

    const { request } = dataOf(await room.client.next(1, "permission"), "permission");

    await room.client.call("answer", { thread: 1, request, choice: "allow" });
    await room.client.call("answer", { thread: 1, request, choice: "deny" });

    assert.equal(dataOf(await room.client.idle(1), "turnEnded").reason, "endTurn");
    assert.match(textOf(room.client.eventsOf(1)), /Done\. The list no longer jumps/);
    assert.doesNotMatch(textOf(room.client.eventsOf(1)), /stays as it was/);
  });
});

test("an answer that was not offered is refused and the request stays open", async () => {
  // TEST_POINT: R9, a refused answer is asked again in the same place, never answered for the user
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "edit");

    const { request } = dataOf(await room.client.next(1, "permission"), "permission");
    const refused = await room.client.send("answer", { thread: 1, request, choice: "maybe" });

    assert.equal(refused.error?.code, "badRequest");
    assert.equal(room.client.eventsOf(1).filter((heard) => heard.event === "turnEnded").length, 0);

    await room.client.call("answer", { thread: 1, request, choice: "deny" });

    assert.equal(dataOf(await room.client.idle(1), "turnEnded").reason, "endTurn");
    assert.match(textOf(room.client.eventsOf(1)), /stays as it was/);
  });
});

test("a question with several choices takes a choice and an own answer", async () => {
  // TEST_POINT: stage 2, a question lists its choices and the user may write their own answer
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "questions");

    const asked = dataOf(await room.client.next(1, "question"), "question");

    assert.equal(asked.questions.length, 2);
    assert.equal(asked.questions[1]?.multiple, true);
    assert.ok((asked.questions[0]?.choices.length ?? 0) > 1);
    await room.client.call("reply", { thread: 1, request: asked.request, answers: ANSWERS });
    assert.equal(dataOf(await room.client.idle(1), "turnEnded").reason, "endTurn");

    assert.match(
      textOf(room.client.eventsOf(1)),
      /The layout is \*\*Columns\*\*, with: Sidebar, A clock\./,
    );
  });
});

test("a refused reply leaves the question open and a declined one closes it", async () => {
  // TEST_POINT: R9, a question can be declined, and a wrong reply is asked again in the same place
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "questions");

    const { request } = dataOf(await room.client.next(1, "question"), "question");
    const wrong = [{ labels: ["Nowhere"] }, { labels: [] }];
    const refused = await room.client.send("reply", { thread: 1, request, answers: wrong });

    assert.equal(refused.error?.code, "badRequest");
    await room.client.call("reply", { thread: 1, request, answers: null });
    assert.equal(dataOf(await room.client.idle(1), "turnEnded").reason, "endTurn");
    assert.match(textOf(room.client.eventsOf(1)), /I take the columns and show every part/);
  });
});

test("a request of an unknown thread is refused with unknownThread", async () => {
  // TEST_POINT: the app learns that a thread has no session, instead of a silent success
  await inRoom(async (room) => {
    await assert.rejects(
      room.client.call("answer", { thread: 99, request: 1, choice: "allow" }),
      (error) => {
        return error instanceof Refused && error.code === "unknownThread";
      },
    );
  });
});
