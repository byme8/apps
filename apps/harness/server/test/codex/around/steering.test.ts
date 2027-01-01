import assert from "node:assert/strict";
import { test } from "node:test";

import { type CodexRoom, withCodex } from "../../support/codex/room";

function returned({ codex }: CodexRoom, clientId?: string): void {
  codex.item({ type: "userMessage", id: `item-${clientId}`, clientId, content: [] });
}

async function twoSteered(room: CodexRoom) {
  await room.open();
  await room.say();

  return [await room.steer("Shorter"), await room.steer("And in English")] as const;
}

test("a steered message is read only when Codex returns it with our id", async () => {
  await withCodex(async (room) => {
    const [first, second] = await twoSteered(room);
    const [steered] = room.codex.requests("turn/steer");

    assert.deepEqual(
      [steered?.expectedTurnId, steered?.clientUserMessageId],
      ["turn-1", first.uuid],
    );

    returned(room);
    returned(room, "harness-note");
    await room.settled();
    assert.deepEqual(room.all("read"), []);

    returned(room, second.uuid);
    returned(room, second.uuid);
    returned(room, first.uuid);
    room.codex.endTurn();

    assert.deepEqual(await room.next("turnEnded"), { reason: "endTurn" });
    assert.deepEqual(room.all("read"), [{ message: second.message }, { message: first.message }]);
  });
});

test("unread messages come back after Stop", async () => {
  await withCodex(async (room) => {
    const [first, second] = await twoSteered(room);

    returned(room, first.uuid);
    await room.call("interrupt");

    assert.deepEqual(await room.next("turnEnded"), {
      reason: "cancelled",
      unread: [second.message],
    });
  });
});

test("unread messages come back when the turn fails", async () => {
  await withCodex(async (room) => {
    const [first, second] = await twoSteered(room);

    returned(room, second.uuid);
    room.codex.endTurn("failed", { message: "It broke.", codexErrorInfo: "other" });

    const { message, unread } = await room.next("failed");

    assert.deepEqual([message, unread], ["It broke.", [first.message]]);
  });
});

test("a message that Codex did not take is refused and does not come back as unread", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.say();

    room.codex.answers["turn/steer"] = () => {
      throw new Error("no active turn to steer");
    };

    await assert.rejects(room.steer("Too late"), { code: "noTurn" });
    await room.call("interrupt");
    assert.deepEqual(await room.next("turnEnded"), { reason: "cancelled" });
  });
});
