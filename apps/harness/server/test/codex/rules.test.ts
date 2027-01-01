import assert from "node:assert/strict";
import { mkdir, readdir, symlink } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";

import { type CodexRoom, withCodex, write } from "../support/codex/room";

type Given = { developerInstructions: string; config: Record<string, unknown> };

async function given(room: CodexRoom): Promise<Given> {
  await room.open();

  return room.codex.requests("thread/start")[0] as Given;
}

function timesIn(text: string, words: string): number {
  return text.split(words).length - 1;
}

function inOrder(text: string, ...words: string[]): void {
  const places = words.map((word) => text.indexOf(word));

  assert.ok(!places.includes(-1), `one of ${words.join(", ")} is not given: ${text}`);

  assert.deepEqual(
    places,
    [...places].sort((one, other) => one - other),
  );
}

test("the project's files are left to Codex, CLAUDE.md where AGENTS.md is missing", async () => {
  await withCodex(async (room) => {
    await write(join(room.folder, ".git", "HEAD"), "");
    await write(join(room.folder, "AGENTS.md"), "OF AGENTS");
    await write(join(room.folder, "CLAUDE.md"), "OF CLAUDE @more.md");
    await write(join(room.folder, "more.md"), "IMPORTED");

    const { config, developerInstructions } = await given(room);

    assert.deepEqual(config.project_doc_fallback_filenames, ["CLAUDE.md"]);
    assert.doesNotMatch(developerInstructions, /OF AGENTS|OF CLAUDE|IMPORTED/);
  });
});

test("in a folder above the project AGENTS.md counts, and CLAUDE.md only without it", async () => {
  await withCodex(async (room) => {
    const { folder, root, codex } = room;

    await mkdir(join(folder, ".git"));
    await write(join(root, "CLAUDE.md"), "ABOVE CLAUDE");

    const { developerInstructions } = await given(room);

    assert.match(developerInstructions, /ABOVE CLAUDE/);

    await write(join(root, "AGENTS.md"), "ABOVE AGENTS");
    await room.open();

    const second = codex.requests("thread/start")[1] as Given | undefined;

    assert.match(second?.developerInstructions ?? "", /ABOVE AGENTS/);
    assert.doesNotMatch(second?.developerInstructions ?? "", /ABOVE CLAUDE/);
  });
});

test("imports are followed in their folders, each file once, also in a circle", async () => {
  await withCodex(async (room) => {
    const { folder } = room;

    await mkdir(join(folder, ".git"));
    await write(join(folder, "CLAUDE.md"), "FIRST\n@docs/one.md and @docs/two.md.");
    await write(join(folder, "docs", "one.md"), "ONE @two.md @../CLAUDE.md");
    await write(join(folder, "docs", "two.md"), "TWO @one.md");

    const { developerInstructions: text } = await given(room);

    inOrder(text, "ONE", "TWO");
    assert.deepEqual([timesIn(text, "ONE"), timesIn(text, "TWO")], [1, 1]);
    assert.doesNotMatch(text, /FIRST/);
  });
});

test("an example of an import is not followed", async () => {
  await withCodex(async (room) => {
    const { folder } = room;
    const text = "`@span.md`\n```\n@fence.md\n```\n<!-- @comment.md -->\nmail@address.md\n@real.md";

    await write(join(folder, "CLAUDE.md"), text);

    for (const name of ["span", "fence", "comment", "address", "real"]) {
      await write(join(folder, `${name}.md`), `FROM ${name}`);
    }

    const { developerInstructions } = await given(room);

    assert.match(developerInstructions, /FROM real/);
    assert.doesNotMatch(developerInstructions, /FROM (?:span|fence|comment|address)/);
  });
});

test("a project cannot import a file from outside it, not even by a link", async () => {
  await withCodex(async (room) => {
    const { folder, home, root, server } = room;

    await mkdir(join(folder, ".git"));
    await write(join(root, "secret.md"), "SECRET");
    await write(join(home, "private.md"), "SECRET");
    await symlink(join(root, "secret.md"), join(folder, "link.md"));
    await symlink(home, join(folder, "linked"));

    await write(
      join(folder, "CLAUDE.md"),
      `@../secret.md @${root}/secret.md @~/private.md @link.md @linked/private.md @inside.md`,
    );

    await write(join(folder, "inside.md"), "INSIDE");

    const { developerInstructions } = await given(room);

    assert.match(developerInstructions, /INSIDE/);
    assert.doesNotMatch(developerInstructions, /SECRET/);
    assert.match(server.logs.join(""), /outside its place/);
  });
});

test("the user's own file and what it imports from anywhere are given", async () => {
  await withCodex(async (room) => {
    const { folder, home, root } = room;

    await mkdir(join(folder, ".git"));
    await write(join(home, ".claude", "CLAUDE.md"), `OF THE USER @~/mine.md @${root}/other.md`);
    await write(join(home, "mine.md"), "MINE");
    await write(join(root, "other.md"), "OTHER");
    await write(join(root, "CLAUDE.md"), "ABOVE");
    await write(join(folder, "CLAUDE.md"), "@inside.md");
    await write(join(folder, "inside.md"), "INSIDE");

    const { developerInstructions } = await given(room);

    inOrder(developerInstructions, "OF THE USER", "MINE", "OTHER", "ABOVE", "INSIDE");
  });
});

test("the user's settings of Codex stay: instructions in front, names and limits", async () => {
  await withCodex(async (room) => {
    const { codex, folder, home } = room;

    codex.answers["config/read"] = () => ({
      config: {
        developer_instructions: "FROM CONFIG",
        project_doc_fallback_filenames: ["RULES.md"],
        project_doc_max_bytes: 100,
      },
    });

    await write(join(home, ".claude", "CLAUDE.md"), "OF THE USER");
    await write(join(folder, "CLAUDE.md"), "x".repeat(300));

    const { config, developerInstructions } = await given(room);

    inOrder(developerInstructions, "FROM CONFIG", "OF THE USER");
    assert.deepEqual(config.project_doc_fallback_filenames, ["RULES.md", "CLAUDE.md"]);
    assert.equal(config.project_doc_max_bytes, 300);
  });
});

test("a resumed thread gets the rules too, and no file is written for them", async () => {
  await withCodex(async (room) => {
    const { codex, folder, home, root } = room;

    await write(join(home, ".claude", "CLAUDE.md"), "OF THE USER");

    codex.answers["thread/turns/list"] = () => ({ data: [{ id: "turn-7", items: [] }] });
    await room.resume({ session: "codex-thread", mark: "turn-7", sent: [] });

    const resumed = codex.requests("thread/resume")[0] as Given | undefined;

    assert.match(resumed?.developerInstructions ?? "", /OF THE USER/);
    assert.deepEqual(await readdir(join(root, "codex-home")), []);
    assert.deepEqual(await readdir(folder), []);
    assert.deepEqual(await readdir(join(home, ".claude")), ["CLAUDE.md"]);
    assert.ok(!(await readdir(home)).includes(".codex"));
  });
});
