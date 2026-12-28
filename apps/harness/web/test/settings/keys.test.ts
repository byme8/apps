import { expect, test, vi } from "vitest";

import { closes } from "../../src/settings/keys";

vi.mock("../../src/link/carrier", () => ({
  carrier: { subscribe: () => undefined, intend: () => undefined },
}));

const PLAIN = { altKey: false, ctrlKey: false, metaKey: false, shiftKey: false };

test("Escape and the command with W close the window, and nothing else does", () => {
  const command = { ...PLAIN, key: "w", metaKey: true };

  expect(closes({ ...PLAIN, key: "Escape" }, true)).toBe(true);
  expect(closes(command, true)).toBe(true);
  expect(closes({ ...PLAIN, key: "w", ctrlKey: true }, false)).toBe(true);
  expect(closes(command, false)).toBe(false);
  expect(closes({ ...command, shiftKey: true }, true)).toBe(false);
  expect(closes({ ...PLAIN, key: "Escape", altKey: true }, true)).toBe(false);
  expect(closes({ ...PLAIN, key: "w" }, true)).toBe(false);
});
