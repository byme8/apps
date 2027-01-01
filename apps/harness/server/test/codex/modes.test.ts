import assert from "node:assert/strict";
import { test } from "node:test";

import { opened } from "../support/codex/answers";
import { withCodex } from "../support/codex/room";
import type { SessionOption } from "../../src/protocol";

const OWN = "codex-settings";

const PERMISSION_FIELDS = [
  "cwd",
  "sandbox",
  "sandboxPolicy",
  "approvalPolicy",
  "approvalsReviewer",
];

const SETTINGS = {
  plan: ["readOnly", "on-request", "user", "plan"],
  "read-only": ["readOnly", "on-request", "user", "default"],
  "ask-for-approval": ["workspaceWrite", "on-request", "user", "default"],
  "approve-for-me": ["workspaceWrite", "on-request", "auto_review", "default"],
  "full-access": ["dangerFullAccess", "never", "user", "default"],
};

function modeIn(options: SessionOption[]) {
  const option = options.find(({ id }) => id === "mode");
  const values = option?.groups.flatMap((group) => group.values.map(({ value }) => value));

  return { value: option?.value, values };
}

function sentIn(turn: Record<string, unknown>) {
  const { sandboxPolicy, approvalPolicy, approvalsReviewer, collaborationMode } = turn;
  const sandbox = (sandboxPolicy as { type?: string } | undefined)?.type;
  const mode = (collaborationMode as { mode?: string } | undefined)?.mode;

  return [sandbox, approvalPolicy, approvalsReviewer, mode];
}

test("each mode sends its sandbox, policy, reviewer and planning with the turn", async () => {
  await withCodex(async (room) => {
    await room.open();

    for (const [at, [mode, settings]] of Object.entries(SETTINGS).entries()) {
      assert.equal(modeIn(await room.set("mode", mode)).value, mode);
      await room.say();
      assert.deepEqual(sentIn(await room.codex.request("turn/start", at)), settings, mode);
      room.codex.endTurn();
      await room.next("turnEnded");
    }
  });
});

test("a thread starts without a folder and permissions, which would trust it", async () => {
  await withCodex(async (room) => {
    await room.open();

    const [start = {}] = room.codex.requests("thread/start");
    const { config } = start as { config: object };

    for (const field of PERMISSION_FIELDS) {
      assert.ok(!(field in start), field);
    }

    assert.doesNotMatch(Object.keys(config).join(" "), /sandbox|approval|trust|profile|projects/);
  });
});

test("settings that equal a mode are shown as it, and override nothing", async () => {
  const same: [string, object][] = [
    ["read-only", {}],
    ["plan", { collaborationMode: { mode: "plan" } }],
    ["ask-for-approval", { sandbox: { type: "workspaceWrite" } }],
    ["approve-for-me", { sandbox: { type: "workspaceWrite" }, approvalsReviewer: "auto_review" }],
    [
      "full-access",
      { sandbox: { type: "dangerFullAccess" }, approvalPolicy: "never", approvalsReviewer: null },
    ],
  ];

  await withCodex(async (room) => {
    for (const [at, [mode, more]] of same.entries()) {
      room.codex.answers["thread/start"] = () => opened(more);

      const shown = modeIn((await room.open()).options);

      assert.equal(shown.value, mode);
      assert.ok(!shown.values?.includes(OWN));
      await room.say();
      const sent = sentIn(await room.codex.request("turn/start", at));

      assert.deepEqual(sent, Array(4).fill(undefined));
    }
  });
});

test("settings that equal no mode are Codex settings until a mode is picked", async () => {
  const others = [
    { sandbox: { type: "workspaceWrite", networkAccess: true } },
    { sandbox: { type: "workspaceWrite", writableRoots: ["/else"] } },
    { approvalPolicy: { granular: {} } },
    { activePermissionProfile: { id: "mine", extends: null } },
    { activePermissionProfile: { id: ":read-only", extends: "mine" } },
    { sandbox: null },
  ];

  await withCodex(async (room) => {
    for (const [at, more] of others.entries()) {
      room.codex.answers["thread/start"] = () => opened(more);
      assert.equal(modeIn((await room.open()).options).value, OWN);
      await room.say();
      const sent = sentIn(await room.codex.request("turn/start", at));

      assert.deepEqual(sent, Array(4).fill(undefined));
    }

    room.codex.endTurn();
    await room.next("turnEnded");
    await room.set("mode", "ask-for-approval");
    await room.say();

    const sent = sentIn(await room.codex.request("turn/start", others.length));

    assert.deepEqual(sent, SETTINGS["ask-for-approval"]);
  });
});

test("modes that the requirements of Codex forbid are not offered and cannot be set", async () => {
  const forbidding: [object, string[]][] = [
    [{ allowedSandboxModes: ["read-only"] }, ["plan", "read-only"]],
    [
      { allowedApprovalPolicies: ["on-request"] },
      ["plan", "read-only", "ask-for-approval", "approve-for-me"],
    ],
    [
      { allowedApprovalsReviewers: ["user"] },
      ["plan", "read-only", "ask-for-approval", "full-access"],
    ],
    [{ allowedPermissionProfiles: { ":read-only": true } }, ["plan", "read-only"]],
  ];

  await withCodex(async (room) => {
    for (const [requirements, offered] of forbidding) {
      room.codex.answers["configRequirements/read"] = () => ({ requirements });

      const { values = [] } = modeIn((await room.open()).options);

      assert.deepEqual(values, offered);

      for (const mode of Object.keys(SETTINGS).filter((known) => !offered.includes(known))) {
        await assert.rejects(room.set("mode", mode), { code: "badRequest" }, mode);
      }
    }
  });
});
