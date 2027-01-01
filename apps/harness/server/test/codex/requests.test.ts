import assert from "node:assert/strict";
import { test } from "node:test";

import { type CodexRoom, withCodex } from "../support/codex/room";

const COMMAND = "item/commandExecution/requestApproval";
const CHANGE = "item/fileChange/requestApproval";
const ACCESS = "item/permissions/requestApproval";

const LASTING = [
  { acceptWithExecpolicyAmendment: { execpolicy_amendment: ["curl"] } },
  { applyNetworkPolicyAmendment: { network_policy_amendment: { host: "x", action: "allow" } } },
  "acceptForever",
];

const RUN = { itemId: "run", command: "/bin/zsh -lc 'curl example.com'", reason: "To fetch it" };
const EDIT = { type: "fileChange", id: "edit", status: "inProgress" };
const ADDED = [{ path: "new.txt", diff: "hello\n", kind: { type: "add" } }];

async function working(room: CodexRoom, mode?: string): Promise<void> {
  await room.open();

  if (mode) {
    await room.set("mode", mode);
  }

  await room.say();
}

function names(choices: { id: string }[]): string[] {
  return choices.map(({ id }) => id);
}

test("a command is asked for with the choices that Codex offers, and no lasting rule", async () => {
  const cases: [unknown[] | undefined, string[]][] = [
    [
      ["accept", "acceptForSession", ...LASTING, "decline", "cancel"],
      ["allow", "session", "deny"],
    ],
    [
      ["accept", "cancel"],
      ["allow", "stop"],
    ],
    [
      ["accept", ...LASTING],
      ["allow", "deny"],
    ],
    [LASTING, ["deny"]],
    [undefined, ["allow", "deny"]],
  ];

  await withCodex(async (room) => {
    await working(room);

    for (const [availableDecisions, offered] of cases) {
      room.codex.ask(COMMAND, { ...RUN, availableDecisions });

      const { tool, choices } = await room.next("permission");

      assert.deepEqual(names(choices), offered);
      assert.equal(tool.title, "curl example.com");
      assert.deepEqual(tool.input, [{ kind: "command", value: "curl example.com" }]);
      assert.deepEqual(tool.content, [{ kind: "text", value: "To fetch it" }]);
    }
  });
});

test("the answer reaches Codex once as its own decision, and only what was offered", async () => {
  await withCodex(async (room) => {
    await working(room);

    for (const [choice, decision] of [
      ["allow", "accept"],
      ["session", "acceptForSession"],
      ["deny", "decline"],
    ]) {
      const { id, reply } = room.codex.ask(COMMAND, {
        ...RUN,
        availableDecisions: ["accept", "acceptForSession", "decline"],
      });

      const { request } = await room.next("permission");

      await assert.rejects(room.call("answer", { request, choice: "stop" }), {
        code: "badRequest",
      });

      assert.equal(room.codex.replyTo(id), undefined);
      await room.call("answer", { request, choice });
      await room.call("answer", { request, choice: "allow" });
      assert.deepEqual((await reply).result, { decision });
    }

    await room.settled();
    assert.equal(room.codex.heard.filter(({ result }) => result?.decision).length, 3);
    assert.deepEqual(room.all("tool").at(-1), { id: "run", status: "rejected" });
  });
});

test("a file change shows its diff and is asked for outside Plan", async () => {
  await withCodex(async (room) => {
    await working(room, "read-only");
    room.codex.item({ ...EDIT, changes: ADDED }, false);

    const { reply } = room.codex.ask(CHANGE, { itemId: "edit", reason: null });
    const { request, tool, choices } = await room.next("permission");
    const path = `${room.folder}/new.txt`;

    assert.deepEqual(names(choices), ["allow", "session", "deny"]);
    assert.deepEqual(tool.content, [{ kind: "diff", value: { path, new: "hello\n" } }]);
    await room.call("answer", { request, choice: "allow" });
    assert.deepEqual((await reply).result, { decision: "accept" });
  });
});

test("in Plan a file change is declined unasked, also after another mode is picked", async () => {
  await withCodex(async (room) => {
    await working(room, "plan");
    room.codex.item({ ...EDIT, changes: ADDED }, false);

    const first = await room.codex.ask(CHANGE, { itemId: "edit" }).reply;

    await room.set("mode", "full-access");

    const second = await room.codex.ask(CHANGE, { itemId: "edit" }).reply;

    assert.deepEqual([first.result, second.result], Array(2).fill({ decision: "decline" }));
    await room.settled();
    assert.deepEqual(room.all("permission"), []);

    const shown = JSON.stringify(room.all("tool"));

    assert.match(shown, /nothing is changed in Plan/);
  });
});

test("more access is given for the turn, for the session or not at all", async () => {
  const permissions = { network: { enabled: true }, fileSystem: { write: ["/else"] } };

  await withCodex(async (room) => {
    await working(room);

    for (const [choice, result] of [
      ["allow", { permissions, scope: "turn" }],
      ["session", { permissions, scope: "session" }],
      ["deny", { permissions: {}, scope: "turn" }],
    ] as const) {
      const { reply } = room.codex.ask(ACCESS, { itemId: "more", reason: "To save", permissions });
      const { request, tool } = await room.next("permission");
      const [input] = tool.input ?? [];

      assert.deepEqual(JSON.parse(input?.value ?? ""), { network: true, write: ["/else"] });
      await room.call("answer", { request, choice });
      assert.deepEqual((await reply).result, result);
    }
  });
});

test("a request too large to show is refused, not shown in part", async () => {
  await withCodex(async (room) => {
    await working(room);

    const command = "x".repeat(13 * 1024 * 1024);
    const { result } = await room.codex.ask(COMMAND, { itemId: "run", command }).reply;

    assert.deepEqual(result, { decision: "decline" });
    await room.settled();
    assert.deepEqual(room.all("permission"), []);
    assert.equal(room.all("tool").at(-1)?.status, "failed");
  });
});
