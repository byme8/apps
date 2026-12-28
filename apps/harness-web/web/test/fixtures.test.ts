import { expect, test, vi } from "vitest";

import { applied, NOTHING } from "../src/link/apply";
import { furtherApplied, NOTHING_FURTHER } from "../src/link/further";
import { next, whole } from "./fixtures";
import { AROUND } from "./fixtures/around";
import { CONSOLE_BATCHES } from "./fixtures/console";
import { MESSAGE_BOX } from "./fixtures/message-box";
import { PAGES } from "./fixtures/pages";
import { SETTINGS_BATCHES } from "./fixtures/settings";
import { TERMINAL } from "./fixtures/terminal";
import { TOGETHER } from "./fixtures/together";

vi.mock("../src/link/carrier", () => ({
  carrier: { subscribe: () => undefined, intend: () => undefined },
}));

const CHANGED = Object.entries({
  ...MESSAGE_BOX,
  ...PAGES,
  ...TOGETHER,
  ...AROUND,
  ...TERMINAL,
});

const before = applied(NOTHING, whole(1, {}));

test.each(CHANGED)("the picture %s changes what is seen", (name, changes) => {
  const now = applied(before, next(2, ...changes));

  if (name !== "empty") {
    expect(now).not.toEqual({ ...before, number: 2 });
  }
});

test("a further window takes its settings and its console", () => {
  for (const batch of Object.values(SETTINGS_BATCHES)) {
    expect(furtherApplied(NOTHING_FURTHER, batch).settings).not.toBeNull();
  }

  for (const batch of Object.values(CONSOLE_BATCHES)) {
    expect(furtherApplied(NOTHING_FURTHER, batch).console.state).not.toBeNull();
  }
});

test("a further window forgets the answers to earlier forms", () => {
  const now = furtherApplied(NOTHING_FURTHER, CONSOLE_BATCHES.used ?? next(1));

  expect(now.console.used).toHaveLength(1);
  expect(furtherApplied(now, next(2)).console.used).toEqual([]);
});
