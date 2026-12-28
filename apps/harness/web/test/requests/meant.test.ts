import { expect, test } from "vitest";

import { isMeant, SOONEST_ANSWER_MS } from "../../src/requests/meant";

const SHOWN_AT = 1000;

const click = (detail: number, after: number) => ({ detail, timeStamp: SHOWN_AT + after });

test("the second click of a double click answers nothing, however late it comes", () => {
  expect(isMeant(click(2, 5000), SHOWN_AT)).toBe(false);
  expect(isMeant(click(3, 5000), SHOWN_AT)).toBe(false);
});

test("a click that comes before the request could be seen answers nothing", () => {
  expect(isMeant(click(1, 5000), null)).toBe(false);
  expect(isMeant(click(1, -20), SHOWN_AT)).toBe(false);
  expect(isMeant(click(1, SOONEST_ANSWER_MS - 1), SHOWN_AT)).toBe(false);
  expect(isMeant(click(1, SOONEST_ANSWER_MS), SHOWN_AT)).toBe(true);
});

test("a key answers at once", () => {
  expect(isMeant(click(0, 0), SHOWN_AT)).toBe(true);
  expect(isMeant(click(0, 0), null)).toBe(true);
});
