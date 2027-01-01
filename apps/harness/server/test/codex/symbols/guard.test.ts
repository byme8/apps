import assert from "node:assert/strict";
import { join } from "node:path";
import { test } from "node:test";

import { startChild } from "../../support/codex/children";
import {
  CODEX,
  type SymbolRoom,
  callTool,
  opensWithSymbols,
  textOf,
  withSymbols,
} from "../../support/codex/symbols";

const ADDRESS = /src\/link\.rs is an indexed source file[^]*read gives for src\/link\.rs#<name>/;

function patch(header: string): string {
  return `*** Begin Patch\n${header}\n@@\n-old\n+new\n*** End Patch`;
}

async function checked(room: SymbolRoom, header: string, agent = CODEX): Promise<string> {
  const given = { patch: patch(header), folder: room.folder, tool: "apply_patch" };

  return reasonIn(textOf(await callTool(room, ["harness_guard", "check_patch", given], { agent })));
}

function reasonIn(answer: string): string {
  const { hookSpecificOutput: told } = JSON.parse(answer) as {
    hookSpecificOutput?: { permissionDecision: string; permissionDecisionReason: string };
  };

  assert.ok(told === undefined || told.permissionDecision === "deny");

  return told?.permissionDecisionReason ?? "";
}

test("a patch of an indexed file is refused with its address, however it is spelled", async () => {
  await withSymbols(async (room) => {
    await opensWithSymbols(room);
    await room.say();

    const headers = [
      "*** Update File: src/link.rs",
      "*** Delete File: ./src/../src/link.rs",
      `*** Update File: ${join(room.folder, "src/link.rs")}`,
      "  *** Update File: src/link.rs  ",
      "*** Update File: notes.md\n*** Move to: src/link.rs",
      "*** Add File: notes.md\n+x\n*** Update File: src/link.rs",
    ];

    for (const header of headers) {
      assert.match(await checked(room, header), ADDRESS, header);
    }

    await room.settled();

    const rows = room.all("tool");

    assert.deepEqual(
      rows.map(({ status }) => status),
      headers.map(() => "failed"),
    );

    assert.match(JSON.stringify(rows[0]?.content), /indexed source file/);
    assert.deepEqual(rows[0]?.paths, [join(room.folder, "src/link.rs")]);
  });
});

test("a patch of a sub-agent is refused too, and its row stands with the sub-agent", async () => {
  await withSymbols(async (room) => {
    await opensWithSymbols(room);
    await room.say();
    startChild(room, "c1", "writer");
    await room.settled();
    assert.match(await checked(room, "*** Update File: src/link.rs", "c1"), ADDRESS);
    await room.settled();

    const steps = room.all("subAgentStep").filter(({ step }) => step.event === "tool");

    assert.deepEqual(
      steps.map(({ id, step }) => [id, step.event === "tool" && step.data.status]),
      [["c1", "failed"]],
    );

    assert.ok(!room.all("tool").some(({ status }) => status === "failed"));
  });
});

test("a patch of a file that is not indexed is let through", async () => {
  await withSymbols(async (room) => {
    await opensWithSymbols(room);
    await room.say();
    assert.equal(await checked(room, "*** Update File: notes.md"), "");
    assert.equal(await checked(room, "*** Add File: src/style.css"), "");
    await room.settled();
    assert.deepEqual(room.all("tool"), []);
  });
});

test("a patch that cannot be checked is refused", async () => {
  await withSymbols(async (room) => {
    await opensWithSymbols(room);
    await room.say();
    assert.match(await checked(room, "nothing that names a file"), /names no file/);

    room.app.answers.indexedFiles = () => ({ text: "The index is not ready.", failed: true });
    assert.match(await checked(room, "*** Update File: notes.md"), /The index is not ready/);
  });
});

test("the programs that run any script are closed, and the refusal is a failed row", async () => {
  await withSymbols(async (room) => {
    await opensWithSymbols(room);
    await room.say();

    for (const tool of ["mcp__node_repl__js", "mcp__cua_repl__js"]) {
      const given = { tool, folder: room.folder, given: { code: "1" } };
      const told = await callTool(room, ["harness_guard", "check_program", given]);

      assert.match(reasonIn(textOf(told)), /are closed here/);
    }

    await room.settled();

    assert.deepEqual(
      room.all("tool").map(({ status }) => status),
      ["failed", "failed"],
    );
  });
});
