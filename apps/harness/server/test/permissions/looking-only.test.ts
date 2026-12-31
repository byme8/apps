import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, before, test } from "node:test";

import { onlyLooks } from "../../src/providers/claude/permissions/looking-only";

const ROOT = mkdtempSync(join(tmpdir(), "harness-test-agents-"));
const CONFIG = join(ROOT, "config");
const PROJECT = join(ROOT, "project");
const FOLDER = join(PROJECT, "app");
const PLUGIN = join(ROOT, "plugin");
const known = process.env.CLAUDE_CONFIG_DIR;

function write(file: string, text: string): void {
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, text);
}

function agent(name: string, ...lines: string[]): string {
  return ["---", `name: ${name}`, ...lines, "---", "", "disallowedTools: Edit", ""].join("\n");
}

before(() => {
  process.env.CLAUDE_CONFIG_DIR = CONFIG;
  mkdirSync(FOLDER, { recursive: true });

  const own = join(PROJECT, ".claude", "agents");

  write(join(own, "a.md"), agent("critic", "disallowedTools: Write, Edit"));
  write(join(own, "b.md"), agent("lister", "disallowedTools:", "  - Bash", "  - Edit"));
  write(join(own, "c.md"), agent("writer", "disallowedTools: NotebookEdit, Bash"));
  write(join(own, "d.md"), agent("twice", "description: may edit"));
  write(join(CONFIG, "agents", "d.md"), agent("twice", "disallowedTools: Edit"));
  write(join(CONFIG, "agents", "e.md"), agent("own", 'disallowedTools: ["Edit"]'));
  write(join(PLUGIN, "agents", "f.md"), agent("critic", "disallowedTools: Edit"));
  write(join(PLUGIN, "agents", "g.md"), agent("coder", "tools: Read, Edit"));

  write(
    join(CONFIG, "plugins", "installed_plugins.json"),
    JSON.stringify({ version: 2, plugins: { "team@market": [{ installPath: PLUGIN }] } }),
  );
});

after(() => {
  if (known === undefined) {
    delete process.env.CLAUDE_CONFIG_DIR;
  } else {
    process.env.CLAUDE_CONFIG_DIR = known;
  }

  rmSync(ROOT, { recursive: true, force: true });
});

test("an agent whose definition denies Edit only looks", async () => {
  for (const name of ["Explore", "Plan", "critic", "lister", "own", "team:critic"]) {
    assert.equal(await onlyLooks(name, FOLDER), true, name);
  }
});

test("every other agent may edit, and the project's definition comes first", async () => {
  for (const name of ["", "general-purpose", "writer", "twice", "team:coder", "other:critic"]) {
    assert.equal(await onlyLooks(name, FOLDER), false, name);
  }
});
