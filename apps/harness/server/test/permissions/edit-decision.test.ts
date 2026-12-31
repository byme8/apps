import assert from "node:assert/strict";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { decided } from "../../src/providers/claude/permissions/edit-decision";
import type { EditRules } from "../../src/providers/claude/permissions/edit-rules";

const FOLDER = join(tmpdir(), "harness-test-edit-decision");
const INSIDE = join(FOLDER, "src", "a.ts");
const OUTSIDE = join(tmpdir(), "harness-test-elsewhere", "a.ts");
const PROTECTED = join(FOLDER, ".vscode", "a.ts");

type Rules = { denies?: boolean; asks?: boolean; allows?: boolean; blocksOutside?: boolean };

function answer(mode: string | undefined, path: string, given: Rules = {}): string {
  const rules = {
    folders: [FOLDER],
    isPartial: false,
    blocksOutside: given.blocksOutside ?? false,
    denies: () => given.denies ?? false,
    asks: () => given.asks ?? false,
    allows: () => given.allows ?? false,
  } as unknown as EditRules;

  return decided({ mode, named: [path], files: [{ path, old: "a", new: "b" }], rules }).answer;
}

test("each mode decides on an edit inside and outside the folder", () => {
  const answers = ["default", "acceptEdits", "auto", "bypassPermissions", "dontAsk", "plan"].map(
    (mode) => [mode, answer(mode, INSIDE), answer(mode, OUTSIDE), answer(mode, PROTECTED)],
  );

  assert.deepEqual(answers, [
    ["default", "ask", "ask", "ask"],
    ["acceptEdits", "allow", "ask", "ask"],
    ["auto", "pass", "pass", "pass"],
    ["bypassPermissions", "pass", "pass", "pass"],
    ["dontAsk", "deny", "deny", "deny"],
    ["plan", "deny", "deny", "deny"],
  ]);
});

test("a deny rule and an unknown mode refuse in every case", () => {
  for (const mode of ["default", "acceptEdits", "auto", "bypassPermissions", "dontAsk"]) {
    assert.equal(answer(mode, INSIDE, { denies: true, allows: true }), "deny");
  }

  assert.equal(answer(undefined, INSIDE), "deny");
  assert.equal(answer("bypassPermissions", OUTSIDE, { blocksOutside: true }), "deny");
});

test("an ask rule asks also where the mode would allow", () => {
  for (const mode of ["default", "acceptEdits", "auto", "bypassPermissions"]) {
    assert.equal(answer(mode, INSIDE, { asks: true, allows: true }), "ask");
  }
});

test("an allow rule spares the question in Manual, but not for a protected folder", () => {
  assert.equal(answer("default", INSIDE, { allows: true }), "allow");
  assert.equal(answer("default", PROTECTED, { allows: true }), "ask");
});
