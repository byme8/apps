import assert from "node:assert/strict";
import { test } from "node:test";

import { CODEX_THREAD } from "../support/codex/answers";
import { withCodex } from "../support/codex/room";

const MESSAGE = "8b1f7c1e-0000-4000-8000-000000000001";
const KNOWN = { session: CODEX_THREAD, mark: "turn-7", sent: [MESSAGE] };

function turn(id: string, ...messages: string[]): object {
  const items = messages.map((clientId) => ({ type: "userMessage", id: `item-${id}`, clientId }));

  return { id, items: [...items, { type: "agentMessage", id: `answer-${id}` }] };
}

test("a new thread starts Codex, says who it is and streams an answer", async () => {
  await withCodex(async (room) => {
    const { codex, folder } = room;
    const { session, options } = await room.open();

    assert.equal(session, CODEX_THREAD);
    assert.deepEqual(codex.args, [["app-server"]]);
    assert.equal((await room.next("process")).pid, codex.pids[0]);
    assert.ok(options.some(({ id, value }) => id === "model" && value === "large"));
    assert.deepEqual(codex.requests("config/read"), [{ cwd: folder }]);

    const uuid = await room.say("Hello", "What was said before");
    const { threadId, clientUserMessageId, input } = await codex.request("turn/start");

    assert.deepEqual([threadId, clientUserMessageId], [CODEX_THREAD, uuid]);

    assert.deepEqual(
      (input as { text: string }[]).map(({ text }) => text),
      ["What was said before", "Hello"],
    );

    codex.tell("item/agentMessage/delta", { itemId: "a", delta: "Hi " });
    codex.tell("item/agentMessage/delta", { itemId: "a", delta: "the" });
    codex.item({ type: "agentMessage", id: "a", text: "Hi there" });
    codex.endTurn();

    assert.deepEqual(await room.next("turnEnded"), { reason: "endTurn" });

    assert.equal(
      room
        .all("text")
        .map(({ text }) => text)
        .join(""),
      "Hi there",
    );

    assert.deepEqual(room.all("mark"), [{ mark: "turn-1" }]);
  });
});

test("what belongs to another Codex thread is not shown", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.say();
    room.codex.tell("item/agentMessage/delta", { threadId: "other", itemId: "a", delta: "No" });
    const turn = { id: "x", status: "completed" };

    room.codex.tell("turn/completed", { threadId: "other", turn });
    await room.settled();

    assert.deepEqual([room.all("text"), room.all("turnEnded")], [[], []]);
  });
});

test("a thread goes on when its last turn is the known one", async () => {
  await withCodex(async (room) => {
    room.codex.answers["thread/turns/list"] = () => ({ data: [turn("turn-7", MESSAGE)] });

    const { session, mark, read } = await room.resume(KNOWN);
    const [asked] = room.codex.requests("thread/resume");

    assert.deepEqual([session, mark, read], [CODEX_THREAD, "turn-7", [MESSAGE]]);
    assert.equal(asked?.threadId, CODEX_THREAD);
    assert.deepEqual(room.codex.requests("thread/start"), []);
  });
});

test("the known turn is looked for on older pages", async () => {
  await withCodex(async (room) => {
    room.codex.answers["thread/turns/list"] = ({ cursor }) => {
      if (cursor === "older") {
        return { data: [turn("turn-7", MESSAGE)] };
      }

      return { data: [turn("turn-8", MESSAGE)], nextCursor: "older" };
    };

    assert.equal((await room.resume(KNOWN)).mark, "turn-8");
  });
});

test("a thread that went on or was rewritten outside Harness is not resumed", async () => {
  const foreign = [turn("turn-8", "written-elsewhere"), turn("turn-7", MESSAGE)];
  const rewritten = [turn("turn-3", MESSAGE)];

  for (const data of [foreign, rewritten]) {
    await withCodex(async (room) => {
      room.codex.answers["thread/turns/list"] = () => ({ data });

      await assert.rejects(room.resume(KNOWN), { code: "sessionGone", message: /outside Harness/ });
      assert.deepEqual(room.codex.requests("thread/resume"), []);
      assert.deepEqual(room.codex.requests("thread/start"), []);
    });
  }
});

test("a thread that Codex has lost is missing, unless it never had a turn", async () => {
  await withCodex(async (room) => {
    room.codex.answers["thread/turns/list"] = () => {
      throw new Error("no rollout found for thread id codex-thread");
    };

    await assert.rejects(room.resume(KNOWN), { code: "sessionGone", message: /missing/ });

    const started = await room.resume({ session: CODEX_THREAD, sent: [] });

    assert.equal(started.session, CODEX_THREAD);
    assert.equal(room.codex.requests("thread/start").length, 1);
    assert.deepEqual(room.codex.requests("thread/resume"), []);
  });
});
