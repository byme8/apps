import assert from "node:assert/strict";
import { test } from "node:test";

import { CODEX_THREAD, opened } from "../../support/codex/answers";
import { type CodexRoom, THREAD, withCodex } from "../../support/codex/room";
import { waysIn } from "../../support/codex/tools";

const COPY = "codex-copy";
const MESSAGES = ["first", "second", "third"];

const TURNS = MESSAGES.map((clientId, at) => ({
  id: `turn-${at + 1}`,
  items: [{ type: "userMessage", id: `item-${at}`, clientId }],
}));

const NEWEST_FIRST = TURNS.toReversed();
const FORK = { thread: 2, session: CODEX_THREAD, fork: true };

function endsWhenSteered({ codex }: CodexRoom): void {
  codex.answers["turn/steer"] = ({ clientUserMessageId: clientId }, tell) => {
    const turn = { id: "turn-1", status: "completed" };
    const item = { type: "userMessage", id: "steered", clientId, content: [] };

    tell("item/completed", { threadId: CODEX_THREAD, item });
    tell("turn/completed", { threadId: CODEX_THREAD, turn });

    return {};
  };
}

test("a fork is cut at the last finished turn while the original works on", async () => {
  await withCodex(async (room) => {
    const { codex } = room;

    codex.answers["thread/turns/list"] = () => ({ data: NEWEST_FIRST });
    codex.answers["thread/fork"] = () => opened({ thread: { id: COPY } });

    endsWhenSteered(room);

    await room.open();
    await room.say();

    const copy = await room.resume({ ...FORK, mark: "turn-2", sent: MESSAGES });
    const [asked] = codex.requests("thread/fork");

    assert.deepEqual([asked?.threadId, asked?.lastTurnId], [CODEX_THREAD, "turn-2"]);

    assert.deepEqual([copy.session, copy.mark, copy.read], [COPY, "turn-2", ["first", "second"]]);

    const [own, its] = [codex.requests("thread/start")[0], asked].map((given) => {
      return waysIn(given).harness?.headers;
    });

    assert.ok(own && its);
    assert.notDeepEqual(own, its);
    assert.deepEqual([codex.running, codex.requests("turn/interrupt")], [2, []]);

    await room.steer("Go on");
    assert.deepEqual(await room.next("turnEnded"), { reason: "endTurn" });

    assert.deepEqual(
      room.client.eventsOf(THREAD).filter(({ event }) => event === "failed"),
      [],
    );
  });
});

test("a turn that was killed is left out of a fork, with its message", async () => {
  await withCodex(async (room) => {
    const { codex } = room;

    codex.answers["thread/turns/list"] = () => ({ data: NEWEST_FIRST });

    codex.answers["thread/fork"] = ({ lastTurnId }) => {
      if (lastTurnId !== "turn-1") {
        throw new Error(`lastTurnId ${String(lastTurnId)} identifies an in-progress turn`);
      }

      return opened({ thread: { id: COPY } });
    };

    const copy = await room.resume({ ...FORK, mark: "turn-3", sent: MESSAGES });

    assert.deepEqual(
      codex.requests("thread/fork").map(({ lastTurnId }) => lastTurnId),
      ["turn-3", "turn-2", "turn-1"],
    );

    assert.deepEqual([copy.session, copy.mark, copy.read], [COPY, "turn-1", ["first"]]);
    assert.deepEqual(codex.requests("thread/start"), []);
  });
});

test("a fork of a conversation without a finished turn begins anew", async () => {
  await withCodex(async (room) => {
    const copy = await room.resume({ ...FORK, sent: [] });

    assert.deepEqual([copy.session, copy.read], [CODEX_THREAD, []]);
    assert.deepEqual(room.codex.requests("thread/fork"), []);
    assert.equal(room.codex.requests("thread/start").length, 1);
  });
});
