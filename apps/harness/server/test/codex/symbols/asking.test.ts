import assert from "node:assert/strict";
import { test } from "node:test";

import { startChild } from "../../support/codex/children";
import type { Posted } from "../../support/codex/tools";
import {
  type SymbolRoom,
  edits,
  opensWithSymbols,
  runs,
  textOf,
  withSymbols,
} from "../../support/codex/symbols";

type Fate = "asks" | "does" | "refuses";

const FATES: Record<string, { edit: Fate; worker: Fate }> = {
  plan: { edit: "refuses", worker: "asks" },
  "read-only": { edit: "asks", worker: "asks" },
  "ask-for-approval": { edit: "does", worker: "asks" },
  "approve-for-me": { edit: "does", worker: "does" },
  "full-access": { edit: "does", worker: "does" },
};

const FORM = "mcpServer/elicitation/request";

async function fateOf({ app }: SymbolRoom, called: Promise<Posted>): Promise<Fate> {
  const before = app.allowed;
  const isError = (await called).body.result?.isError;

  if (isError) {
    return "refuses";
  }

  return app.allowed > before ? "asks" : "does";
}

test("each mode says who is asked for an edit and for a worker", async () => {
  await withSymbols(async (room) => {
    await opensWithSymbols(room);
    room.app.allows = true;

    for (const [mode, { edit, worker }] of Object.entries(FATES)) {
      await room.set("mode", mode);
      await room.say();
      assert.equal(await fateOf(room, edits(room)), edit, `an edit in ${mode}`);
      assert.equal(await fateOf(room, runs(room, "return 1")), worker, `a worker in ${mode}`);
      room.codex.endTurn();
      await room.next("turnEnded");
    }

    const written = Object.values(FATES).filter(({ edit }) => edit !== "refuses").length;

    assert.equal(room.app.of("editSymbols").length, written);
  });
});

test("an edit that leads out of the folder is asked for also where edits are not", async () => {
  await withSymbols(async (room) => {
    await opensWithSymbols(room, "ask-for-approval");
    room.app.allows = true;
    room.app.answers.planEdit = () => ({ files: [{ path: "/elsewhere/a.rs", new: "" }] });
    await room.say();
    assert.equal(await fateOf(room, edits(room)), "asks");
  });
});

test("an edit or a worker that the user refuses does nothing", async () => {
  await withSymbols(async (room) => {
    await opensWithSymbols(room, "read-only");
    await room.say();

    for (const call of [edits(room), runs(room, "return 1")]) {
      const { request } = await room.next("permission");

      await room.call("answer", { request, choice: "deny" });
      assert.match(textOf(await call), /the user refused this/);
    }

    assert.deepEqual([room.app.of("editSymbols"), room.app.of("keepSources")], [[], []]);
  });
});

test("a sub-agent has the stricter of the mode it began in and the present one", async () => {
  const orders = [
    ["read-only", "full-access"],
    ["full-access", "read-only"],
  ] as const;

  for (const [began, now] of orders) {
    await withSymbols(async (room) => {
      await opensWithSymbols(room, began);
      room.app.allows = true;
      await room.say();
      startChild(room, "c1", "writer");
      await room.settled();
      room.codex.endTurn();
      await room.next("turnEnded");
      await room.set("mode", now);
      await room.say();

      const what = `began in ${began}, now ${now}`;

      assert.equal(await fateOf(room, edits(room, { agent: "c1" })), "asks", what);
      assert.equal(await fateOf(room, runs(room, "return 1", { agent: "c1" })), "asks", what);
    });
  }
});

test("Codex's own question for our tools is shown only where its model may decide", async () => {
  await withSymbols(async (room) => {
    await opensWithSymbols(room);

    const ask = (serverName: string, tool: string) =>
      room.codex.ask(FORM, {
        serverName,
        mode: "form",
        message: "May it run?",
        requestedSchema: { type: "object", properties: {} },
        _meta: { codex_approval_kind: "mcp_tool_call", tool_name: tool },
      });

    await room.set("mode", "ask-for-approval");
    await room.say();

    for (const [server, tool] of [
      ["harness_edit", "edit"],
      ["harness_workers", "run_worker"],
    ] as const) {
      assert.equal((await ask(server, tool).reply).result?.action, "accept");
    }

    assert.deepEqual(room.all("permission"), []);
    room.codex.endTurn();
    await room.next("turnEnded");
    await room.set("mode", "approve-for-me");
    await room.say();

    const { reply } = ask("harness_workers", "run_worker");
    const { request } = await room.next("permission");

    await room.call("answer", { request, choice: "deny" });
    assert.notEqual((await reply).result?.action, "accept");
  });
});
