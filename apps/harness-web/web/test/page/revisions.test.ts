import { expect, test } from "vitest";

import { revisionsOf } from "../../src/page/large/revisions";

test("a new version waits behind the one that is shown", () => {
  expect(revisionsOf("a", "b")).toEqual({ shown: "a", next: "b" });
});

test("the version that is shown is not loaded again", () => {
  expect(revisionsOf("a", "a")).toEqual({ shown: "a", next: null });
});
