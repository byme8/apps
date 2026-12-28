import { expect, test, vi } from "vitest";

vi.mock("../../src/composer/field", () => ({ appendText: vi.fn() }));
vi.mock("../../src/composer/keys", () => ({ refuseEnter: vi.fn() }));

const { cleaned } = await import("../../src/page/offered");

test("an offer has at most 4,000 characters, and none of them is cut in half", () => {
  expect(cleaned("a".repeat(5_000))).toHaveLength(4_000);
  expect(cleaned("\u{1F600}".repeat(5_000))).toBe("\u{1F600}".repeat(4_000));
});

test("signs that cannot be seen or turn the writing are left out", () => {
  const hidden = "\u0000\u0007\u001B\u007F\u0085\u061C\u200E\u200F\u202E\u2066\u2069";
  const tags = "\u{E0001}\u{E0041}\u{E007F}";

  expect(cleaned(`a${hidden}${tags}b`)).toBe("ab");
});

test("line breaks and tabs stay", () => {
  expect(cleaned("a\r\nb\rc\n\td")).toBe("a\nb\nc\n\td");
});
