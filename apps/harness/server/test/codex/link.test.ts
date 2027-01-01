import assert from "node:assert/strict";
import { test } from "node:test";

import { withCodex } from "../support/codex/room";

const NOT_HANDLED = -32_601;

function said(id: string, text: string): object {
  return { type: "agentMessage", id, text };
}

test("what Codex says and Harness does not know is skipped, and the turn goes on", async () => {
  await withCodex(async (room) => {
    const { codex, server } = room;

    await room.open();
    await room.say();
    codex.tell("thread/invented", { some: "thing" });
    codex.item({ type: "invented", id: "x" }, false);
    codex.item({ type: "invented", id: "x" });
    codex.item({ no: "type" });
    codex.tell("item/agentMessage/delta", { wrong: "form" });
    codex.send({ id: 99_999, result: {} });
    codex.order({ line: "this is not JSON" });
    codex.order({ line: "[1, 2]" });
    codex.item(said("a", "Still here"));
    codex.endTurn();

    assert.deepEqual(await room.next("turnEnded"), { reason: "endTurn" });
    assert.deepEqual(room.all("text"), [{ messageId: "a", text: "Still here" }]);
    assert.deepEqual([room.all("tool"), room.all("failed")], [[], []]);

    const logs = server.logs.join("");

    assert.match(logs, /thread\/invented/);
    assert.match(logs, /of the type invented/);
    assert.ok(!logs.includes("this is not JSON"));
  });
});

test("a line that arrives in pieces keeps its letters whole", async () => {
  await withCodex(async (room) => {
    const { codex } = room;

    await room.open();
    await room.say();

    const params = { threadId: "codex-thread", item: said("a", "Привіт \u{1F600}") };
    const line = Buffer.from(`${JSON.stringify({ method: "item/completed", params })}\n`);

    for (const byte of line) {
      codex.order({ bytes: Buffer.from([byte]).toString("base64") });
    }

    codex.endTurn();
    await room.next("turnEnded");
    assert.deepEqual(room.all("text"), [{ messageId: "a", text: "Привіт \u{1F600}" }]);
  });
});

test("a request that nobody handles is refused, so that Codex does not wait", async () => {
  await withCodex(async (room) => {
    await room.open();

    for (const method of ["item/tool/call", "account/chatgptAuthTokens/refresh", "constructor"]) {
      const { error, result } = await room.codex.ask(method, { itemId: "x" }).reply;

      assert.equal(error?.code, NOT_HANDLED);
      assert.equal(result, undefined);
    }

    const wrong = await room.codex.ask("item/fileChange/requestApproval", { no: "id" }).reply;

    assert.equal(wrong.error?.code, NOT_HANDLED);
    await room.settled();
    assert.deepEqual(room.all("permission"), []);
  });
});

test("an answer in an unknown form stops the start with a reason", async () => {
  await withCodex(async (room) => {
    room.codex.answers["thread/start"] = () => ({ threads: [] });

    await assert.rejects(room.open(), { code: "agent", message: /thread\/start/ });
  });
});

test("Codex that ends by itself fails its thread with its last words, and no other", async () => {
  await withCodex(async (room) => {
    const { codex, client } = room;

    await room.open(2);
    await room.open();
    await room.say();
    codex.order({ complaint: "out of memory" });
    codex.order({ exit: 3 });

    const failed = await room.next("failed");

    assert.equal(failed.sessionEnded, true);
    assert.match(failed.message, /the code 3/);
    assert.match(failed.detail, /out of memory/);
    assert.deepEqual(room.all("turnEnded"), []);

    assert.deepEqual(
      client.eventsOf(2).filter(({ event }) => event === "failed"),
      [],
    );

    await assert.rejects(room.call("prompt", { message: 9, uuid: "u", text: "Go" }), {
      code: "unknownThread",
    });

    await room.open();
    await room.say("Again");
  });
});

test("Codex that ends while it starts gives its last words", async () => {
  await withCodex(async (room) => {
    const { codex, client } = room;

    codex.answers["model/list"] = () => {
      codex.order({ complaint: "bad config" });
      codex.order({ exit: 1 });

      return undefined;
    };

    const params = { thread: 1, harness: "codex", folder: room.folder };
    const { error } = await client.send("create", params);

    assert.match(error?.message ?? "", /the code 1/);
    assert.match((error as { detail?: string }).detail ?? "", /bad config/);
    assert.deepEqual(room.all("failed"), []);
  });
});

test("closing a thread stops its turn and ends Codex without a failure", async () => {
  await withCodex(async (room) => {
    const { codex } = room;

    await room.open();
    await room.say();
    await room.call("close");

    assert.equal(codex.requests("turn/interrupt").length, 1);
    await codex.until("the end of Codex", () => (codex.closed === 1 ? true : undefined));
    assert.deepEqual(room.all("failed"), []);
    await assert.rejects(room.call("interrupt"), { code: "unknownThread" });
  });
});

test("Codex that does not end is killed", async () => {
  await withCodex(async (room) => {
    const { codex } = room;

    codex.answers["turn/interrupt"] = () => undefined;
    await room.open();
    await room.say();

    codex.order({ stay: true });
    await room.settled();
    await room.call("close");
    await codex.until("the end of Codex", () => (codex.running === 0 ? true : undefined));
    assert.equal(codex.closed, 1);
  });
});
