import assert from "node:assert/strict";
import { test } from "node:test";

import { inRoom, open, say } from "./support/room";

const LONGEST = 20_000;

test("history-tools writes the entries that the limits are measured with", async () => {
  // TEST_POINT: the limits of D18 are for 2,002 entries with tool rows and diffs
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "history-tools fast");
    await room.client.idle(1);

    const events = room.client.eventsOf(1);
    const texts = events.filter(({ event }) => event === "text");

    const tools = events.flatMap((heard) => (heard.event === "tool" ? [heard.data] : []));

    const diffs = tools.flatMap(({ content = [] }) => {
      return content.flatMap((part) => (part.kind === "diff" ? [part.value] : []));
    });

    const lines = diffs.map((diff) => diff.new.split("\n").length - 1);

    assert.equal(texts.length, 1401);
    assert.equal(tools.length, 600);
    assert.equal(diffs.length, 150);
    assert.equal(Math.max(...lines), LONGEST);
  });
});
