import assert from "node:assert/strict";
import { test } from "node:test";

import { type CodexRoom, withCodex } from "../support/codex/room";

const COMMAND = "item/commandExecution/requestApproval";
const ACCESS = "item/permissions/requestApproval";
const FORM = "mcpServer/elicitation/request";
const QUESTION = "item/tool/requestUserInput";

const CALL = {
  serverName: "notes",
  mode: "form",
  message: "May it write?",
  requestedSchema: { type: "object", properties: {} },
};

const OF_TOOL = { codex_approval_kind: "mcp_tool_call", tool_name: "write", persist: ["session"] };
const ASKED = { id: "q", header: "Way", question: "Which way?", options: null };

function askAll({ codex }: CodexRoom) {
  return [
    codex.ask(COMMAND, { itemId: "run", command: "ls" }),
    codex.ask(ACCESS, { itemId: "more", permissions: { network: { enabled: true } } }),
    codex.ask(FORM, { ...CALL, _meta: OF_TOOL }),
    codex.ask(QUESTION, { itemId: "question", questions: [ASKED] }),
  ];
}

const REFUSALS = [
  { decision: "cancel" },
  { permissions: {}, scope: "turn" },
  { action: "cancel", content: null, _meta: null },
  { answers: {} },
];

async function shown(room: CodexRoom): Promise<number[]> {
  await room.next("question");

  const all = [...room.all("permission"), ...room.all("question")];

  assert.equal(all.length, 4);

  return all.map(({ request }) => request).sort();
}

function closed(room: CodexRoom): number[] {
  const all = [...room.all("permissionClosed"), ...room.all("questionClosed")];

  return all.map(({ request }) => request).sort();
}

test("Stop refuses every open request, before the turn is interrupted", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.say();

    const asked = askAll(room);

    await shown(room);
    await room.call("interrupt");

    const replies = await Promise.all(asked.map(({ reply }) => reply));

    assert.deepEqual(
      replies.map(({ result }) => result),
      REFUSALS,
    );

    const { heard } = room.codex;
    const stopped = heard.findIndex(({ method }) => method === "turn/interrupt");

    assert.ok(replies.every((reply) => heard.indexOf(reply) < stopped));
    assert.deepEqual(room.all("turnEnded"), [{ reason: "cancelled" }]);
  });
});

test("a request that comes while the turn is stopped is refused and not shown", async () => {
  await withCodex(async (room) => {
    const { codex } = room;
    let late: ReturnType<typeof askAll> = [];

    codex.answers["turn/interrupt"] = async () => {
      late = askAll(room);
      await Promise.all(late.map(({ reply }) => reply));
      codex.endTurn("interrupted");

      return {};
    };

    await room.open();
    await room.say();
    await room.call("interrupt");

    const replies = await Promise.all(late.map(({ reply }) => reply));

    assert.deepEqual(
      replies.map(({ result }) => result),
      REFUSALS,
    );

    assert.deepEqual([room.all("permission"), room.all("question")], [[], []]);
  });
});

test("the end of a turn answers and closes every card that is left", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.say();

    const asked = askAll(room);
    const requests = await shown(room);

    room.codex.endTurn();
    await room.next("turnEnded");

    const replies = await Promise.all(asked.map(({ reply }) => reply));

    assert.deepEqual(
      replies.map(({ result }) => result),
      REFUSALS,
    );

    assert.deepEqual(closed(room), requests);
  });
});

test("a request that Codex settles itself closes its card and cannot be answered", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.say();

    const [command, , , question] = askAll(room);

    await shown(room);

    const ofCommand = room.all("permission")[0]?.request ?? 0;
    const ofQuestion = room.all("question")[0]?.request ?? 0;

    for (const { id = "" } of [command, question].filter((asked) => asked !== undefined)) {
      room.codex.tell("serverRequest/resolved", { requestId: id });
    }

    await room.settled();
    assert.deepEqual(closed(room), [ofCommand, ofQuestion].sort());
    await room.call("answer", { request: ofCommand, choice: "allow" });
    await room.call("reply", { request: ofQuestion, answers: null });
    await room.settled();
    assert.equal(room.codex.replyTo(command?.id ?? ""), undefined);
    assert.equal(room.codex.replyTo(question?.id ?? ""), undefined);
  });
});

test("a tool of a server is asked for, and a form that cannot be shown is declined", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.say();

    const { reply } = room.codex.ask(FORM, { ...CALL, _meta: OF_TOOL });
    const { request, choices } = await room.next("permission");

    assert.deepEqual(
      choices.map(({ id }) => id),
      ["allow", "session", "deny"],
    );

    await room.call("answer", { request, choice: "session" });
    assert.deepEqual((await reply).result?._meta, { persist: "session" });

    const fields = { type: "object", properties: { name: { type: "string" } } };

    for (const more of [
      { requestedSchema: fields },
      { mode: "url", requestedSchema: undefined },
      { _meta: { codex_requires_user_input: true } },
      { _meta: { codex_approval_kind: "invented" } },
    ]) {
      const { result } = await room.codex.ask(FORM, { ...CALL, ...more }).reply;

      assert.equal(result?.action, "decline");
    }

    await room.settled();
    assert.equal(room.all("permission").length, 1);
    assert.match(JSON.stringify(room.all("tool").at(-1)), /cannot show/);
  });
});
