import { expect, test } from "vitest";

import { writtenPath } from "../../src/composer/pickers/rows";
import { follow, type Followed, wordAt } from "../../src/composer/pickers/word";
import MENTIONS from "./mentions.json";

const NOTHING: Followed = { seen: "", word: null, closed: null };

function typedAt(marked: string): [string, string, string] | null {
  const caret = marked.indexOf("|");
  const word = wordAt(marked.replace("|", ""), caret);

  return word && [word.source, word.written, word.typed];
}

test.each([
  ["/|", ["commands", "/", ""]],
  ["/re|view now", ["commands", "/review", "re"]],
  ["|/review", null],
  ["/review |now", null],
  ["say /re|", null],
  ["Look at @ro|", ["files", "@ro", "ro"]],
  ["@ro|ws.ts now", ["files", "@rows.ts", "ro"]],
  ["mail me@home|", null],
  ["Глянь @звіт|", ["files", "@звіт", "звіт"]],
  ['See @"my fi|le.txt" now', ["files", '@"my file.txt"', "my fi"]],
  ['See @"my fi|', ["files", '@"my fi', "my fi"]],
  ['See @"my file.txt"| now', ["files", '@"my file.txt"', "my file.txt"]],
  ['See @"my file.txt" |now', null],
  ['See @"my\nfile|', null],
  ["one @two\nthree|", null],
])("the word at the caret of %s", (marked, wanted) => {
  expect(typedAt(marked)).toEqual(wanted);
});

test("only typing opens the list, and moving the caret follows an open one", () => {
  const moved = follow({ ...NOTHING, seen: "see @rows" }, "see @rows", 9);

  expect(moved.word).toBeNull();

  const open = follow(NOTHING, "see @rows", 9);
  const back = follow(open, "see @rows", 7);

  expect(open.word?.typed).toBe("rows");
  expect(back.word?.typed).toBe("ro");
  expect(follow(back, "see @rows", 2).word).toBeNull();
});

test("a closed list stays closed until its word changes", () => {
  const open = follow(NOTHING, "/rev", 4);
  const closed: Followed = { seen: "/rev", word: null, closed: open.word };
  const moved = follow(closed, "/rev", 2);

  expect(moved.word).toBeNull();
  expect(follow(moved, "/revi", 5).word?.typed).toBe("revi");
});

test("a path is written as the core writes it", () => {
  for (const { path, mention } of MENTIONS.written) {
    expect(writtenPath(path)).toBe(mention);
  }
});

test.each(MENTIONS.found)("the file at the caret of $before|$after", (one) => {
  const { before, after, word: written, typed } = one;
  const found = wordAt(before + after, before.length);
  const file = found?.source === "files" ? found : null;

  expect([file?.written ?? null, file?.typed ?? null]).toEqual([written, typed]);
});
