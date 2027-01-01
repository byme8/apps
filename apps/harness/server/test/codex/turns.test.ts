import assert from "node:assert/strict";
import { test } from "node:test";

import { withCodex } from "../support/codex/room";

const LATER = { willRetry: true, error: { message: "Reconnecting... 1/5" } };

test("an error that Codex tries again neither ends the turn nor is shown", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.say();
    room.codex.tell("error", LATER);
    await room.settled();
    assert.deepEqual([room.all("turnEnded"), room.all("failed")], [[], []]);

    room.codex.endTurn();
    assert.deepEqual(await room.next("turnEnded"), { reason: "endTurn" });
    assert.deepEqual(room.all("failed"), []);
  });
});

test("a message with the answer does not end the turn before Codex does", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.say();
    room.codex.item({ type: "agentMessage", id: "a", text: "Done", phase: "final_answer" });
    await room.settled();

    assert.deepEqual(room.all("turnEnded"), []);
  });
});

test("each failure of a turn tells its reason, and the thread goes on", async () => {
  const signedOut = { responseStreamConnectionFailed: { httpStatusCode: 401 } };

  const cases = [
    { info: "unauthorized", kind: "signIn" },
    { info: signedOut, kind: "signIn" },
    { info: "usageLimitExceeded", kind: "agent" },
    { info: { httpConnectionFailed: { httpStatusCode: null } }, kind: "agent" },
    { info: null, kind: "agent" },
  ];

  await withCodex(async (room) => {
    await room.open();

    for (const [at, { info: codexErrorInfo, kind }] of cases.entries()) {
      const message = `Failure ${at}`;

      await room.say();
      room.codex.endTurn("failed", { message, codexErrorInfo, additionalDetails: "More" });

      assert.deepEqual(await room.next("failed"), {
        kind,
        message,
        detail: "More",
        sessionEnded: false,
        unread: [],
      });
    }

    assert.deepEqual(room.all("turnEnded"), []);
  });
});

test("a turn that Codex refuses to start fails, and the next one can start", async () => {
  await withCodex(async (room) => {
    const usual = room.codex.answers["turn/start"];

    room.codex.answers["turn/start"] = () => {
      throw new Error("no such model");
    };

    await room.open();
    await room.say();

    const failed = await room.next("failed");

    assert.deepEqual([failed.message, failed.sessionEnded], ["no such model", false]);

    room.codex.answers["turn/start"] = usual ?? (() => ({}));
    await room.say();
    room.codex.endTurn();
    await room.next("turnEnded");
  });
});

test("an end in an unknown form ends the turn as failed instead of never", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.say();
    room.codex.tell("turn/completed", { turn: { id: "turn-1", status: "invented" } });

    assert.equal((await room.next("failed")).sessionEnded, false);
  });
});

test("Stop interrupts the running turn, which ends as cancelled", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.call("interrupt");
    assert.deepEqual(room.codex.requests("turn/interrupt"), []);

    await room.say();
    await room.call("interrupt");

    assert.deepEqual(room.codex.requests("turn/interrupt"), [
      { threadId: "codex-thread", turnId: "turn-1" },
    ]);

    assert.deepEqual(room.all("turnEnded"), [{ reason: "cancelled" }]);
  });
});

test("a turn that fails while it is stopped counts as stopped", async () => {
  await withCodex(async (room) => {
    room.codex.answers["turn/interrupt"] = () => {
      room.codex.endTurn("failed", { message: "Broken off", codexErrorInfo: null });

      return {};
    };

    await room.open();
    await room.say();
    await room.call("interrupt");

    assert.deepEqual(room.all("turnEnded"), [{ reason: "cancelled" }]);
    assert.deepEqual(room.all("failed"), []);
  });
});

test("a second message during a turn is refused", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.say();

    await assert.rejects(room.call("prompt", { message: 2, uuid: "u", text: "More" }), {
      code: "badRequest",
    });

    assert.equal(room.codex.requests("turn/start").length, 1);
  });
});
