import assert from "node:assert/strict";
import { test } from "node:test";

import { startChild } from "../../support/codex/children";
import {
  CODEX,
  HOLD,
  LET_GO,
  type SymbolRoom,
  edits,
  opensWithSymbols,
  textOf,
  withSymbols,
} from "../../support/codex/symbols";

const LARGE = { path: "/work/src/link.rs", old: "", new: "x".repeat(13 * 1024 * 1024) };

function held({ codex }: SymbolRoom): string[] {
  return codex.heard
    .filter(({ method }) => method === HOLD || method === LET_GO)
    .map(({ method, params }) => `${method === HOLD ? "hold" : "let go"} ${params?.threadId}`);
}

const ONCE = [`hold ${CODEX}`, `let go ${CODEX}`];

async function begun(body: (room: SymbolRoom) => Promise<void>): Promise<void> {
  await withSymbols(async (room) => {
    await opensWithSymbols(room, "read-only");
    await room.say();
    await body(room);
  });
}

async function letGo(room: SymbolRoom): Promise<void> {
  await room.codex.request(LET_GO);
  await room.settled();
}

test("a card holds Codex's time once and lets it go once, for yes and for no", async () => {
  for (const choice of ["allow", "deny"]) {
    await begun(async (room) => {
      const called = edits(room);
      const { request } = await room.next("permission");

      await room.settled();
      assert.deepEqual(held(room), [`hold ${CODEX}`]);
      await room.call("answer", { request, choice });
      await called;
      await letGo(room);
      assert.deepEqual(held(room), ONCE, choice);
    });
  }
});

test("Stop lets go of the time once", async () => {
  await begun(async (room) => {
    const called = edits(room);

    await room.next("permission");
    await room.call("interrupt");
    assert.match(textOf(await called), /the user stopped the turn/);
    await letGo(room);
    assert.deepEqual(held(room), ONCE);
  });
});

test("the end of the turn withdraws the card and lets go once", async () => {
  await begun(async (room) => {
    const called = edits(room);
    const { request } = await room.next("permission");

    room.codex.endTurn();
    assert.deepEqual(await room.next("permissionClosed"), { request });
    await called;
    await letGo(room);
    assert.deepEqual(held(room), ONCE);
  });
});

test("a call that Codex gives up withdraws its card, lets go once and writes nothing", async () => {
  await begun(async (room) => {
    const giveUp = new AbortController();
    const called = edits(room, { signal: giveUp.signal });
    const given = assert.rejects(called);
    const { request } = await room.next("permission");

    giveUp.abort();
    await given;
    assert.deepEqual(await room.next("permissionClosed"), { request });
    await letGo(room);
    assert.deepEqual(held(room), ONCE);
    assert.deepEqual(room.app.of("editSymbols"), []);
  });
});

test("a card too large to show is refused, and lets go once", async () => {
  await begun(async (room) => {
    room.app.answers.planEdit = () => ({ files: [LARGE] });
    assert.match(textOf(await edits(room)), /Nothing was written/);
    await letGo(room);
    assert.deepEqual(held(room), ONCE);
    assert.deepEqual([room.all("permission"), room.app.of("editSymbols")], [[], []]);
  });
});

test("the time is not let go before Codex has answered that it holds it", async () => {
  await begun(async (room) => {
    let answer: (told: object) => void = () => undefined;

    const answered = new Promise<object>((resolve) => {
      answer = resolve;
    });

    room.codex.answers[HOLD] = () => answered;

    const called = edits(room);
    const { request } = await room.next("permission");

    await room.call("answer", { request, choice: "allow" });
    await called;
    await room.settled();
    assert.deepEqual(held(room), [`hold ${CODEX}`]);
    answer({});
    await letGo(room);
    assert.deepEqual(held(room), ONCE);
  });
});

test("a card shows although Codex does not hold the time, which is then not let go", async () => {
  await begun(async (room) => {
    room.codex.answers[HOLD] = () => {
      throw new Error("no such method");
    };

    const called = edits(room);
    const { request } = await room.next("permission");

    await room.call("answer", { request, choice: "allow" });
    assert.equal((await called).body.result?.isError, false);
    await room.settled();
    await room.settled();
    assert.deepEqual(held(room), [`hold ${CODEX}`]);
  });
});

test("the time of the sub-agent that asks is held, not that of its parent", async () => {
  await begun(async (room) => {
    startChild(room, "c1", "writer");
    await room.settled();

    const called = edits(room, { agent: "c1" });
    const { request } = await room.next("permission");

    await room.call("answer", { request, choice: "allow" });
    await called;
    await letGo(room);
    assert.deepEqual(held(room), ["hold c1", "let go c1"]);
  });
});

test("a lost session ends the call of its open card, and nothing is written", async () => {
  await begun(async (room) => {
    const called = edits(room).catch(() => undefined);

    await room.next("permission");
    await room.settled();
    room.codex.order({ exit: 3 });

    const { sessionEnded } = await room.next("failed");

    assert.equal(sessionEnded, true);
    await called;
    assert.deepEqual(held(room), [`hold ${CODEX}`]);
    assert.deepEqual(room.app.of("editSymbols"), []);
    assert.ok(!room.server.logs.join("").includes("unhandled"));
  });
});
