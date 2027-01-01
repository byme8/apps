import assert from "node:assert/strict";
import { test } from "node:test";

import type { Answer } from "../../src/protocol";
import { type CodexRoom, withCodex } from "../support/codex/room";

const QUESTION = "item/tool/requestUserInput";
const SECRET = "hunter2";

const WAY = {
  id: "way",
  header: "Way",
  question: "Which way?",
  options: [
    { label: "Left", description: "Past the mill" },
    { label: "Right", description: "Over the bridge" },
  ],
};

const WHY = { id: "why", header: "", question: "Why?", options: null };

async function asked(room: CodexRoom, questions: object[] = [WAY, WHY]) {
  const { id, reply } = room.codex.ask(QUESTION, { itemId: "q", questions });
  const card = await room.next("question");

  return { id, reply, card };
}

async function working(room: CodexRoom): Promise<void> {
  await room.open();
  await room.say();
}

test("a question is shown whole, and each answer goes to the question it is for", async () => {
  await withCodex(async (room) => {
    await working(room);

    const { reply, card } = await asked(room);

    assert.deepEqual(card.questions, [
      { header: "Way", text: "Which way?", multiple: false, choices: WAY.options },
      { header: "", text: "Why?", multiple: false, choices: [] },
    ]);

    assert.deepEqual([card.tool.title, card.tool.status], ["Question: Way", "pending"]);

    const answers: Answer[] = [{ labels: ["Right"] }, { labels: [], other: "It is shorter" }];

    await room.call("reply", { request: card.request, answers });

    assert.deepEqual((await reply).result, {
      answers: { way: { answers: ["Right"] }, why: { answers: ["It is shorter"] } },
    });

    await room.settled();

    const row = room.all("tool").at(-1);

    assert.equal(row?.status, "completed");
    assert.match(JSON.stringify(row?.content), /Right.*It is shorter/);
  });
});

test("a declined question is answered with nothing and says so", async () => {
  await withCodex(async (room) => {
    await working(room);

    const { reply, card } = await asked(room);

    await room.call("reply", { request: card.request, answers: null });
    assert.deepEqual((await reply).result, { answers: {} });
    await room.settled();

    const row = room.all("tool").at(-1);

    assert.equal(row?.status, "declined");
    assert.match(JSON.stringify(row?.content), /The user declined to answer/);
  });
});

test("an answer that does not fit is refused, and the question stays open", async () => {
  await withCodex(async (room) => {
    await working(room);

    const { id, reply, card } = await asked(room);
    const { request } = card;

    for (const answers of [[], [{ labels: ["Up"] }, { labels: [], other: "x" }]]) {
      await assert.rejects(room.call("reply", { request, answers }), { code: "badRequest" });
    }

    assert.equal(room.codex.replyTo(id), undefined);
    await room.call("reply", { request, answers: null });
    await reply;
  });
});

test("a question for a secret is not asked, and only a note is left", async () => {
  await withCodex(async (room) => {
    await working(room);

    const secret = { id: "key", header: "Key", question: "Your password?", isSecret: true };
    const questions = [WAY, { ...secret, options: null }];
    const { result } = await room.codex.ask(QUESTION, { itemId: "q", questions }).reply;

    assert.deepEqual(result, { answers: {} });
    await room.settled();
    assert.deepEqual(room.all("question"), []);

    const rows = room.all("tool");

    assert.deepEqual(
      rows.map(({ status }) => status),
      ["declined"],
    );

    assert.match(JSON.stringify(rows), /asked for a secret/);

    await assert.rejects(
      room.call("reply", { request: "q", answers: [{ labels: [], other: SECRET }] }),
      { code: "badRequest" },
    );

    assert.ok(!JSON.stringify(room.client.events).includes(SECRET));
  });
});

test("an answer after the question is closed goes nowhere", async () => {
  await withCodex(async (room) => {
    await working(room);

    const { id, reply, card } = await asked(room, [WHY]);

    room.codex.endTurn();
    assert.deepEqual((await reply).result, { answers: {} });
    assert.deepEqual(await room.next("questionClosed"), { request: card.request });

    const answers = [{ labels: [], other: "Too late" }];

    await room.call("reply", { request: card.request, answers });
    await room.settled();

    const replies = room.codex.heard.filter((frame) => frame.id === id && !frame.method);

    assert.equal(replies.length, 1);
    assert.equal(room.codex.requests("turn/start").length, 1);
    assert.equal(room.codex.requests("turn/steer").length, 0);
    assert.equal(room.all("tool").at(-1)?.status, "withdrawn");
  });
});
