import assert from "node:assert/strict";
import { test } from "node:test";

import { Background } from "../../src/providers/claude/session/background";
import { recorder } from "../support/claude";

function started() {
  const { events, sink } = recorder();
  const background = new Background(sink);
  const states = () => events.map((event) => (event.data as { working: boolean }).working);

  return { background, states };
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
