import { expect, test } from "vitest";

import { footOf } from "../../src/sub-agent/words";
import { wayOf } from "../../src/sub-agent/way";
import { DETAILS } from "../fixtures/around";
import { permission } from "../scenes";

const PLAIN = { altKey: false, ctrlKey: false, metaKey: false, shiftKey: false };
const working = DETAILS.subAgents[0];
const failed = DETAILS.subAgents[3];
const requests = [permission(4, 1, "Allow it?")];

function pressed(key: string, more = {}) {
  return wayOf({ ...PLAIN, key, ...more }, 400);
}

function said(foot: Parameters<typeof footOf>[0], run = working) {
  return footOf(foot, { agent: "Fake agent", run, requests });
}

test("the keys of the view", () => {
  expect(pressed("Escape")).toBe("back");
  expect(pressed("ArrowDown")).toEqual({ by: 40 });
  expect(pressed("PageUp")).toEqual({ by: -360 });
  expect(pressed("ArrowDown", { shiftKey: true })).toBeNull();
  expect(pressed("a")).toBeNull();
});

test("the foot says who waits for the user", () => {
  const foot = { hasReported: false, asks: null, request: null };

  expect(said({ ...foot, asks: "question", request: 4 }).said).toMatch(/^It has a question/);

  expect(said({ ...foot, request: 4 })).toEqual({
    said: "The thread is waiting for you.",
    asks: "permission",
  });

  expect(said(foot).said).toMatch(/^A sub-agent takes no messages/);
  expect(said(foot, failed).said).toBe("Fake agent did not report what this one did.");
  expect(said({ ...foot, hasReported: true }, failed).said).toMatch(/^A sub-agent takes/);
});
