import assert from "node:assert/strict";
import { test } from "node:test";

import { frameOf } from "../src/outgoing";
import type { Outgoing } from "../src/protocol";

const MEGABYTE = 1024 * 1024;
const EMOJI = "\u{1F600}";
const TOO_LARGE_ANSWER = "The agent server had an answer that was too large to send.";

function bytesOf(frame: string | undefined): number {
  return Buffer.byteLength(frame ?? "");
}

function hugeText(): Outgoing {
  const text = `a${EMOJI.repeat(3 * MEGABYTE)}`;

  return { thread: 1, event: "text", data: { text } };
}

function manyParts(count: number) {
  return Array.from({ length: count }, () => ({ kind: "text", value: "x".repeat(2048) }));
}

test("text over the frame limit is cut at its limit without breaking a character", () => {
  // TEST_POINT: a cut in the middle of a surrogate pair would make the frame unreadable
  const frame = frameOf(hugeText());
  const text = (JSON.parse(frame ?? "{}") as { data: { text: string } }).data.text;
  const kept = text.split("\n\n[Cut here")[0] ?? "";

  assert.ok(bytesOf(frame) <= 12 * MEGABYTE);
  assert.ok(text.isWellFormed());
  assert.match(text, /\[Cut here: \d+ more characters are not shown\.\]$/);
  assert.equal(kept.length, MEGABYTE - 1);
});

test("a tool event too large even after cutting keeps its card and drops its content", () => {
  // TEST_POINT: the card must stay, so the user can see the tool ran, with a note in its place
  const content = manyParts(13_000);
  const message: Outgoing = { thread: 1, event: "tool", data: { id: "t1", status: "completed" } };

  const frame = frameOf({ ...message, data: { id: "t1", title: "Run", content } as never });
  const sent = JSON.parse(frame ?? "{}") as { data: { id: string; content: unknown } };

  assert.ok(bytesOf(frame) < MEGABYTE);
  assert.equal(sent.data.id, "t1");

  assert.deepEqual(sent.data.content, [
    { kind: "text", value: "The content was too large to show." },
  ]);
});

test("a request too large to show is not sent and fails the thread", () => {
  // TEST_POINT: R9, a request must be shown whole, so one that cannot be is never half shown
  const tool = { id: "t1", content: manyParts(13_000) } as never;

  const frame = frameOf({
    thread: 3,
    event: "permission",
    data: { request: 1, tool, choices: [] },
  });

  const sent = JSON.parse(frame ?? "{}") as {
    thread: number;
    event: string;
    data: { kind: string };
  };

  assert.equal(sent.event, "failed");
  assert.equal(sent.thread, 3);
  assert.equal(sent.data.kind, "agent");
});

test("an event with nothing to give up is dropped, and an answer becomes an error", () => {
  // TEST_POINT: a frame that cannot be sent must not block the connection
  const plan = Array.from({ length: 13_000 }, () => ({
    text: "x".repeat(2048),
    progress: "pending",
  }));

  assert.equal(frameOf({ thread: 1, event: "plan", data: plan as never }), undefined);

  const answer = frameOf({ id: 7, result: manyParts(13_000) });

  const sent = JSON.parse(answer ?? "{}") as {
    id: number;
    error: { code: string; message: string };
  };

  assert.equal(sent.id, 7);
  assert.equal(sent.error.code, "agent");
  assert.equal(sent.error.message, TOO_LARGE_ANSWER);
});

test("a short frame is sent as it is", () => {
  // TEST_POINT: the limit code must not touch an ordinary frame
  const message: Outgoing = { thread: 1, event: "text", data: { text: `${EMOJI} hello` } };

  assert.equal(frameOf(message), JSON.stringify(message));
});

test("a picture is sent whole or not at all", () => {
  // TEST_POINT: half of a picture cannot be read, so it goes before a text is cut
  const content = [{ kind: "text", value: "x".repeat(5 * MEGABYTE) }];
  const data = { id: "t1", content, images: ["i".repeat(8 * MEGABYTE)] };
  const frame = frameOf({ thread: 1, event: "tool", data } as never);
  const sent = JSON.parse(frame ?? "{}") as { data: { id: string; images?: string[] } };

  assert.equal(sent.data.id, "t1");
  assert.equal(sent.data.images, undefined);
});

test("a request with one text that is too long is never shown shortened", () => {
  // TEST_POINT: R9, the user answers only what was shown whole
  const tool = { id: "t1", content: [{ kind: "text", value: "x".repeat(13 * MEGABYTE) }] } as never;

  const frame = frameOf({
    thread: 3,
    event: "permission",
    data: { request: 1, tool, choices: [] },
  });

  assert.equal((JSON.parse(frame ?? "{}") as { event: string }).event, "failed");
});
