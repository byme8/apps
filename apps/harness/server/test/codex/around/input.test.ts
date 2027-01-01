import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";

import { type CodexRoom, withCodex } from "../../support/codex/room";

const PNG = [
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAA",
  "DUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==",
].join("");

const SKILLS = [
  { name: "review", description: "Long", shortDescription: "Review a change", path: "/s/review" },
  { name: "off", description: "Not for use", path: "/s/off", enabled: false },
  { name: "compact", description: "Not ours", path: "/s/compact" },
].map((skill) => ({ enabled: true, ...skill }));

type Input = { type: string; text?: string; url?: string; name?: string; path?: string }[];

async function inputOf(room: CodexRoom, text: string, images: string[] = []): Promise<Input> {
  const at = room.codex.requests("turn/start").length;
  const uuid = `8b1f7c1e-0000-4000-8000-${String(at).padStart(12, "0")}`;

  await room.call("prompt", { message: at + 1, uuid, text, images });

  const { input } = await room.codex.request("turn/start", at);

  room.codex.endTurn();
  await room.next("turnEnded");

  return input as Input;
}

test("a picture goes along with the message, whole and with its type", async () => {
  await withCodex(async (room) => {
    const path = join(room.root, "dot.png");

    await writeFile(path, Buffer.from(PNG, "base64"));
    await room.open();

    const [text, image, ...more] = await inputOf(room, "What is this?", [path]);

    assert.equal(text?.text, "What is this?");
    assert.deepEqual(image, { type: "image", url: `data:image/png;base64,${PNG}` });
    assert.deepEqual(more, []);
  });
});

test("a skill is offered and called by its name, and another slash stays text", async () => {
  await withCodex(async (room) => {
    room.codex.answers["skills/list"] = () => ({ data: [{ skills: SKILLS, errors: [] }] });
    await room.open();

    const commands = await room.next("commands");

    assert.deepEqual(
      commands.map(({ name }) => name),
      ["compact", "review"],
    );

    assert.equal(commands[1]?.description, "Review a change");

    const [text, skill] = await inputOf(room, "/review the last commit");

    assert.equal(text?.text, "$review the last commit");
    assert.deepEqual(skill, { type: "skill", name: "review", path: "/s/review" });

    for (const plain of ["/off now", "/reviewer", "See /review"]) {
      const input = await inputOf(room, plain);

      assert.deepEqual([input.length, input[0]?.text], [1, plain]);
    }
  });
});

test("only exactly /compact compacts", async () => {
  await withCodex(async (room) => {
    const { codex } = room;

    codex.answers["thread/compact/start"] = () => ({});
    await room.open();

    for (const plain of ["/compact now", "/compacted", "Use /compact", "/COMPACT"]) {
      assert.equal((await inputOf(room, plain))[0]?.text, plain);
    }

    assert.deepEqual(codex.requests("thread/compact/start"), []);

    const message = { message: 9, uuid: "8b1f7c1e-0000-4000-8000-000000000099" };

    await room.call("prompt", { ...message, text: " /compact\n" });
    assert.deepEqual(await codex.request("thread/compact/start"), { threadId: "codex-thread" });
    codex.endTurn();
    assert.deepEqual(await room.next("turnEnded"), { reason: "endTurn" });
    assert.equal(codex.requests("turn/start").length, 4);
  });
});
