import assert from "node:assert/strict";
import { test } from "node:test";

import type { SessionOption } from "../../src/protocol";
import { withCodex } from "../support/codex/room";

const UPDATE = "turn/settings/update";

function modeIn(options: SessionOption[] = []) {
  const { value, running } = options.find(({ id }) => id === "mode") ?? {};

  return { value, running };
}

test("another mode during a turn holds from the next one, and says what still runs", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.set("mode", "read-only");
    await room.say();

    const during = modeIn(await room.set("mode", "ask-for-approval"));

    assert.deepEqual(during, { value: "ask-for-approval", running: "read-only" });
    assert.deepEqual(room.codex.requests(UPDATE), []);

    room.codex.endTurn();

    assert.deepEqual(modeIn(await room.next("options")), {
      value: "ask-for-approval",
      running: undefined,
    });

    await room.next("turnEnded");
    await room.say();

    const { sandboxPolicy } = await room.codex.request("turn/start", 1);

    assert.deepEqual(sandboxPolicy, { type: "workspaceWrite" });
  });
});

test("going back to the mode of the turn takes the hint away", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.set("mode", "read-only");
    await room.say();
    await room.set("mode", "full-access");

    const back = modeIn(await room.set("mode", "read-only"));

    assert.deepEqual(back, { value: "read-only", running: undefined });
  });
});

test("another reviewer in the same sandbox holds at once", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.set("mode", "ask-for-approval");
    await room.say();

    const during = modeIn(await room.set("mode", "approve-for-me"));

    assert.deepEqual(during, { value: "approve-for-me", running: undefined });

    assert.deepEqual(room.codex.requests(UPDATE), [
      { threadId: "codex-thread", turnId: "turn-1", approvalsReviewer: "auto_review" },
    ]);
  });
});

test("a change that Codex does not take at once is told as one for the next turn", async () => {
  await withCodex(async (room) => {
    for (const answer of [() => ({ status: "rejected" }), undefined]) {
      if (answer) {
        room.codex.answers[UPDATE] = answer;
      } else {
        delete room.codex.answers[UPDATE];
      }

      await room.open();
      await room.set("mode", "ask-for-approval");
      await room.say();

      const during = modeIn(await room.set("mode", "approve-for-me"));

      assert.deepEqual(during, { value: "approve-for-me", running: "ask-for-approval" });
    }
  });
});

test("the plan is never changed in the middle of a turn", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.set("mode", "plan");
    await room.say();

    assert.equal(modeIn(await room.set("mode", "read-only")).running, "plan");
    assert.deepEqual(room.codex.requests(UPDATE), []);
  });
});
