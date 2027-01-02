import assert from "node:assert/strict";
import { test } from "node:test";

import { CODEX_THREAD, MODELS, model } from "../../support/codex/answers";
import { type CodexRoom, withCodex } from "../../support/codex/room";
import { playSmall } from "../../support/codex/small";

const LUNA = model("gpt-6-luna", {
  supportedReasoningEfforts: [{ reasoningEffort: "minimal" }, { reasoningEffort: "low" }],
});

const QUESTION = {
  purpose: "topics",
  harness: "codex",
  instructions: "Name it.",
  text: "A talk about limits",
  form: { type: "object" },
};

async function askedWith(room: CodexRoom) {
  assert.deepEqual(await room.call("askSmall", QUESTION), { answer: { topic: "Limits" } });

  const { codex } = room;
  const start = codex.requests("thread/start").at(-1);
  const turn = codex.requests("turn/start").at(-1);

  assert.deepEqual(
    [start?.ephemeral, start?.sandbox, start?.approvalPolicy],
    [true, "read-only", "never"],
  );

  assert.deepEqual(turn?.outputSchema, QUESTION.form);

  return [start?.model, turn?.effort];
}

test("the small model is Luna, else the default model, with its first listed effort", async () => {
  await withCodex(async (room) => {
    playSmall(room.codex, () => ({ topic: "Limits" }));
    assert.deepEqual(await askedWith(room), ["large", "low"]);

    room.codex.answers["model/list"] = () => ({ data: [...MODELS, LUNA] });
    assert.deepEqual(await askedWith(room), ["gpt-6-luna", "minimal"]);
  });
});

test("the small model names a new thread once, by its first message", async () => {
  await withCodex(async (room) => {
    const { codex } = room;

    playSmall(codex, () => ({ title: " Limits  of Codex " }));
    await room.open();
    await room.say("How do limits work?");
    codex.endTurn();
    assert.deepEqual(await room.next("title"), { title: "Limits of Codex" });

    const small = codex.requests("turn/start")[1] as { input: { text: string }[] };

    assert.ok(small.input[0]?.text.includes("How do limits work?"));

    await room.say("And now?");
    codex.endTurn();
    await room.next("turnEnded");
    await room.settled();
    assert.equal(room.all("title").length, 1);
    assert.equal(codex.requests("thread/start").length, 2);
  });
});

test("a title of the user stays when the small model answers later", async () => {
  await withCodex(async (room) => {
    const { codex } = room;
    let answer: (title: object) => void = () => undefined;

    const answered = new Promise<object>((resolve) => {
      answer = resolve;
    });

    playSmall(codex, () => answered);
    await room.open();
    await room.say();
    codex.endTurn();
    await codex.request("turn/start", 1);
    codex.tell("thread/name/updated", { threadId: CODEX_THREAD, threadName: "Mine" });
    assert.deepEqual(await room.next("title"), { title: "Mine" });

    const { running } = codex;

    answer({ title: "Not mine" });
    await codex.until("the end of the small model", () => codex.running < running || undefined);
    await room.settled();
    assert.deepEqual(room.all("title"), [{ title: "Mine" }]);
  });
});

test("a conversation that goes on is not named again", async () => {
  await withCodex(async (room) => {
    playSmall(room.codex, () => ({ title: "New" }));

    const turn = { id: "turn-0", items: [] };

    room.codex.answers["thread/turns/list"] = () => ({ data: [turn] });
    await room.resume({ session: CODEX_THREAD, mark: "turn-0", sent: [] });
    await room.say();
    room.codex.endTurn();
    await room.next("turnEnded");
    await room.settled();
    assert.equal(room.codex.requests("thread/start").length, 0);
  });
});
