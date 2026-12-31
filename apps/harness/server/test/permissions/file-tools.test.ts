import assert from "node:assert/strict";
import { test } from "node:test";

import { beforeFileTool } from "../../src/providers/claude/permissions/indexed";
import type { Ask } from "../../src/protocol";
import { FOLDER } from "../support/claude";

const WORKTREE = `${FOLDER}/worktree`;

function core(indexed: string[]): Ask {
  return {
    lookUp: async () => "",
    call: async (what) => {
      if (what.kind !== "indexedFiles") {
        return { text: "unexpected", failed: true };
      }

      const found = what.paths.flatMap((path, inside) =>
        indexed.includes(`${what.folder} ${path}`) ? [{ inside, address: "src/a.ts" }] : [],
      );

      return { text: JSON.stringify(found), failed: false };
    },
  };
}

const silent: Ask = {
  lookUp: async () => "",
  call: async () => ({ text: "Harness did not answer in time.", failed: true }),
};

async function reason(ask: Ask, [tool, path]: [string, string], cwd = FOLDER) {
  const hook = beforeFileTool(ask, FOLDER).hooks[0];

  const input = {
    hook_event_name: "PreToolUse",
    tool_name: tool,
    tool_input: { file_path: path },
    tool_use_id: "t1",
    cwd,
  };

  const signal = new AbortController().signal;

  const answer = (await hook?.(input as never, "t1", { signal })) as {
    hookSpecificOutput?: { permissionDecision: string; permissionDecisionReason: string };
  };

  const output = answer.hookSpecificOutput;

  assert.equal(output?.permissionDecision, output && "deny");

  return output?.permissionDecisionReason;
}

test("file tools are refused on an indexed file, with the address to go on with", async () => {
  const ask = core([`${FOLDER} src/a.ts`]);

  assert.match((await reason(ask, ["Read", "src/a.ts"])) ?? "", /outline .*src\/a\.ts#<name>/);

  for (const tool of ["Edit", "Write", "NotebookEdit"]) {
    assert.match((await reason(ask, [tool, "src/a.ts"])) ?? "", /Use edit .*src\/a\.ts#<name>/);
  }
});

test("a file that is not indexed passes, and Grep never does", async () => {
  assert.equal(await reason(core([]), ["Read", "README.md"]), undefined);
  assert.equal(await reason(core([]), ["Write", "src/new.ts"]), undefined);
  assert.match((await reason(core([]), ["Grep", "README.md"])) ?? "", /Grep is not available/);
});

test("a call is refused when the core cannot say whether the file is indexed", async () => {
  assert.match((await reason(silent, ["Read", "README.md"])) ?? "", /did not answer in time/);
});

test("an agent in a worktree is sent to its own copy", async () => {
  const ask = core([`${FOLDER} ${FOLDER}/src/a.ts`]);
  const text = await reason(ask, ["Read", `${FOLDER}/src/a.ts`], WORKTREE);

  assert.match(text ?? "", /use the copy there/);
});
