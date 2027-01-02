import assert from "node:assert/strict";
import { test } from "node:test";

import { Background } from "../../src/providers/claude/session/background";
import { recorder } from "../support/claude";

function started() {
  const { events, sink } = recorder();

  const background = new Background(sink, () => ({
    event: "turnEnded",
    data: { reason: "endTurn" },
  }));

  const states = () =>
    events.flatMap((told) => (told.event === "background" ? [told.data.working] : []));

  return { background, events, states };
}

test("after Stop a run that goes on is told as working again", () => {
  const { background, states } = started();

  background.goOn(1);
  background.stopped();

  assert.deepEqual(states(), [true, true]);

  background.goOn(0);

  assert.equal(states().at(-1), false);
});

test("Stop ends the state of working when no run goes on", () => {
  const { background, states } = started();

  background.noticed({ type: "system", subtype: "init" } as never, false);
  background.stopped();

  assert.deepEqual(states(), [true, false]);
});

test("the end of the session ends the state of working with its runs", () => {
  const { background, states } = started();

  background.goOn(2);
  background.ended();

  assert.deepEqual(states(), [true, false]);
});

test("an agent that wakes by itself is told as a turn of its own", () => {
  const { background, events } = started();

  background.noticed({ type: "system", subtype: "init" } as never, false);
  background.noticed({ type: "result" } as never, false);

  assert.deepEqual(events, [
    { event: "background", data: { working: true } },
    { event: "ownTurn", data: { how: "began" } },
    { event: "ownTurn", data: { how: "ended", reason: "endTurn" } },
    { event: "background", data: { working: false } },
  ]);
});

test("the end of a turn of the user is no turn of the agent's own", () => {
  const { background, events } = started();

  background.noticed({ type: "system", subtype: "init" } as never, true);
  background.noticed({ type: "result" } as never, true);

  assert.deepEqual(events, []);
});
