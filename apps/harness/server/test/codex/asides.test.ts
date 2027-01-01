import assert from "node:assert/strict";
import { test } from "node:test";

import { type CodexRoom, withCodex } from "../support/codex/room";

const TAG = "send_user_message_question_reply";

const ASKING = {
  type: "agentMessage",
  id: "aside",
  text: "",
  questions: [{ title: "Tabs or\nspaces?", options: ["Tabs", "Spaces"] }],
};

const SPACES = [{ labels: ["Spaces"] }];

type Sent = {
  input: { text: string }[];
  clientUserMessageId: string;
  expectedTurnId?: string;
};

async function asked(room: CodexRoom): Promise<number> {
  await room.open();
  await room.say();
  room.codex.item(ASKING);

  return (await room.next("question")).request;
}

function answersIn(params: unknown): object[] {
  const { input, clientUserMessageId: id } = params as Sent;
  const text = input[0]?.text ?? "";

  assert.match(id, /^harness-/);
  assert.ok(text.startsWith(`<${TAG}>\n`) && text.endsWith(`\n</${TAG}>`));

  return JSON.parse(text.slice(TAG.length + 3, -TAG.length - 4)) as object[];
}

function replied(answer: string): object[] {
  const questionItemId = JSON.stringify(["request_user_input_async", "aside", 0]);

  return [{ answer, question: "Tabs or spaces?", questionItemId }];
}

async function ended(room: CodexRoom): Promise<void> {
  room.codex.endTurn();
  await room.next("turnEnded");
}

test("a question asked while Codex works on is answered into the same turn", async () => {
  await withCodex(async (room) => {
    room.codex.answers["turn/steer"] = () => ({});

    const request = await asked(room);

    await room.call("reply", { request, answers: SPACES });

    const steered = await room.codex.request("turn/steer");

    assert.equal(steered.expectedTurnId, "turn-1");
    assert.deepEqual(answersIn(steered), replied("Spaces"));
    await room.settled();
    await ended(room);
    await room.settled();
    assert.equal(room.codex.requests("turn/start").length, 1);
    assert.deepEqual(room.all("background"), []);
  });
});

test("answered after the turn, it wakes Codex, and a refusal does not", async () => {
  await withCodex(async (room) => {
    const first = await asked(room);

    await ended(room);
    assert.deepEqual(room.all("questionClosed"), []);
    await room.call("reply", { request: first, answers: SPACES });
    assert.deepEqual(answersIn(await room.codex.request("turn/start", 1)), replied("Spaces"));
    assert.deepEqual(await room.next("background"), { working: true });

    room.codex.item({ ...ASKING, id: "another" });

    const second = (await room.next("question")).request;

    room.codex.endTurn();
    assert.deepEqual(await room.next("background"), { working: false });
    await room.call("reply", { request: second, answers: null });
    await room.settled();
    assert.equal(room.codex.requests("turn/start").length, 2);
    assert.equal(room.all("turnEnded").length, 1);
  });
});

test("an answer that Codex did not take before the turn ended starts the next one", async () => {
  await withCodex(async (room) => {
    room.codex.answers["turn/steer"] = () => {
      throw new Error("no such turn");
    };

    const request = await asked(room);

    await room.call("reply", { request, answers: SPACES });
    await room.codex.request("turn/steer");
    await room.settled();
    await ended(room);
    assert.deepEqual(answersIn(await room.codex.request("turn/start", 1)), replied("Spaces"));
    room.codex.endTurn();
    await room.settled();
    assert.equal(room.codex.requests("turn/start").length, 2);
  });
});

test("after Stop a late answer starts nothing", async () => {
  await withCodex(async (room) => {
    const request = await asked(room);

    await room.call("interrupt");
    await room.call("reply", { request, answers: SPACES });
    await room.settled();
    assert.equal(room.codex.requests("turn/start").length, 1);
    assert.equal(room.codex.requests("turn/steer").length, 0);
  });
});

test("Stop after the turn takes the question back too", async () => {
  await withCodex(async (room) => {
    const request = await asked(room);

    await ended(room);
    await room.call("interrupt");
    await room.call("reply", { request, answers: SPACES });
    await room.settled();
    assert.equal(room.codex.requests("turn/start").length, 1);
    assert.equal(room.codex.requests("turn/interrupt").length, 0);
  });
});

test("a turn that fails closes the question that was asked aside", async () => {
  await withCodex(async (room) => {
    const request = await asked(room);

    room.codex.endTurn("failed", { message: "The network is down." });
    assert.deepEqual(await room.next("questionClosed"), { request });
    await room.call("reply", { request, answers: SPACES });
    await room.settled();
    assert.equal(room.codex.requests("turn/start").length, 1);
  });
});

test("a turn started by an answer that fails is told, and the thread goes on", async () => {
  await withCodex(async (room) => {
    const request = await asked(room);

    await ended(room);
    await room.call("reply", { request, answers: SPACES });
    await room.codex.request("turn/start", 1);
    room.codex.endTurn("failed", { message: "The network is down." });
    await room.settled();

    const row = room.all("tool").at(-1);

    assert.deepEqual([row?.title, row?.status], ["Go on with your answer", "failed"]);
    assert.deepEqual(room.all("failed"), []);
    assert.deepEqual(room.all("background").at(-1), { working: false });
    await room.say();
    await ended(room);
  });
});

test("a message written while Codex works on an answer joins that turn", async () => {
  await withCodex(async (room) => {
    room.codex.answers["turn/steer"] = () => ({});

    const request = await asked(room);

    await ended(room);
    await room.call("reply", { request, answers: SPACES });
    await room.codex.request("turn/start", 1);
    await room.call("prompt", { message: 9, uuid: "mine", text: "And short lines" });

    const steered = (await room.codex.request("turn/steer")) as Sent;

    assert.equal(steered.expectedTurnId, "turn-2");
    assert.equal(steered.input[0]?.text, "And short lines");
    await room.settled();
    room.codex.endTurn();
    await room.next("turnEnded");
    assert.equal(room.codex.requests("turn/start").length, 2);
  });
});
