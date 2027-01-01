import assert from "node:assert/strict";
import { test } from "node:test";

import { CODEX_THREAD, opened } from "../../support/codex/answers";
import { type CodexRoom, withCodex } from "../../support/codex/room";

const KNOWN = { session: CODEX_THREAD, mark: "turn-1", sent: ["first"] };

type Said = { id: string; clientId?: string };

function hasTurns({ codex }: CodexRoom, ...turns: [string, Said][]): void {
  const data = turns.map(([id, said]) => ({ id, items: [{ type: "userMessage", ...said }] }));

  codex.answers["thread/turns/list"] = () => ({ data: data.toReversed() });
}

const FIRST: [string, Said] = ["turn-1", { id: "item-1", clientId: "first" }];

test("a conversation that is open in another Codex says so, and Retry goes on", async () => {
  await withCodex(
    async (room) => {
      const { codex } = room;

      hasTurns(room, FIRST);

      codex.answers["thread/resume"] = () => {
        throw new Error("thread codex-thread already has an active writer");
      };

      await assert.rejects(room.resume(KNOWN), {
        code: "agent",
        message:
          "The conversation is open in another Codex program. Close it there, then press Retry.",
      });

      await codex.until("the end of Codex", () => codex.running === 0 || undefined);
      codex.answers["thread/resume"] = () => opened();
      assert.equal((await room.resume(KNOWN)).session, CODEX_THREAD);
      assert.deepEqual(codex.requests("thread/start"), []);
    },
    { hurried: true },
  );
});

test("a conversation that the last process still holds is waited for", async () => {
  await withCodex(async (room) => {
    hasTurns(room, FIRST);

    room.codex.answers["thread/resume"] = () => {
      if (room.codex.requests("thread/resume").length === 1) {
        throw new Error("thread codex-thread already has an active writer");
      }

      return opened();
    };

    assert.equal((await room.resume(KNOWN)).session, CODEX_THREAD);
  });
});

test("a wake is not taken for a message from elsewhere, and one of a terminal is", async () => {
  await withCodex(async (room) => {
    hasTurns(room, FIRST, ["turn-2", { id: "item-2", clientId: "harness-1" }]);

    const { mark, read } = await room.resume(KNOWN);

    assert.deepEqual([mark, read], ["turn-2", ["first"]]);

    hasTurns(room, FIRST, ["turn-2", { id: "item-2" }]);
    await assert.rejects(room.resume(KNOWN), { code: "sessionGone", message: /outside Harness/ });
  });
});

test("a message that Codex answered although Harness ended before is known as ours", async () => {
  await withCodex(async (room) => {
    hasTurns(room, FIRST, ["turn-2", { id: "item-2", clientId: "second" }]);

    const { mark, read } = await room.resume({ ...KNOWN, sent: ["first", "second"] });

    assert.deepEqual([mark, read], ["turn-2", ["first", "second"]]);
  });
});
