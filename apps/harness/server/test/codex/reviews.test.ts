import assert from "node:assert/strict";
import { test } from "node:test";

import { withCodex } from "../support/codex/room";

const REVIEW = "item/autoApprovalReview";
const ACTION = { type: "command", command: "curl example.com", cwd: "/" };
const STARTED = { type: "commandExecution", id: "run", command: "curl", cwd: "/" };

test("what the reviewer of Codex decides is shown at the call it was about", async () => {
  await withCodex(async (room) => {
    const { codex } = room;
    const about = { reviewId: "r", targetItemId: "run", action: ACTION };
    const review = { status: "denied", riskLevel: "high", rationale: "It sends data out." };

    await room.open();
    await room.say();
    codex.item({ ...STARTED, status: "inProgress" }, false);
    codex.tell(`${REVIEW}/started`, { ...about, review: { status: "inProgress" } });
    codex.tell(`${REVIEW}/completed`, { ...about, review });
    codex.item({ ...STARTED, status: "declined", aggregatedOutput: "" });
    codex.endTurn();
    await room.next("turnEnded");

    const rows = room.all("tool");

    assert.deepEqual([...new Set(rows.map(({ id }) => id))], ["run"]);
    assert.equal(rows.at(-1)?.status, "rejected");
    assert.match(JSON.stringify(rows.at(-1)?.content), /Refused by.*Risk: high.*sends data out/s);
    assert.deepEqual(room.all("permission"), []);
  });
});

test("a review without a call has a row of its own", async () => {
  await withCodex(async (room) => {
    const action = { type: "networkAccess", host: "example.com", protocol: "https", port: 443 };

    await room.open();
    await room.say();

    room.codex.tell(`${REVIEW}/completed`, {
      reviewId: "r",
      review: { status: "approved" },
      action,
    });

    await room.settled();

    const [row] = room.all("tool");

    assert.deepEqual([row?.title, row?.status], ["Connect to example.com", "completed"]);
  });
});
