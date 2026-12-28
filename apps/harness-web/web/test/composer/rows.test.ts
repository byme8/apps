import { expect, test } from "vitest";

import {
  CAPPED,
  commandRows,
  fileRow,
  hintOf,
  NO_MATCH,
  noteOf,
  READING,
  writtenPath,
} from "../../src/composer/pickers/rows";
import type { FoundFiles } from "../../src/link/types";

const COMMANDS = ["compact", "preview", "review", "план"].map((name) => {
  return { name, description: ` About\n ${name} `, hint: name === "review" ? "[branch]" : null };
});

const WORD = { source: "files", start: 0, end: 1, written: "@", typed: "" } as const;
const FOUND: FoundFiles = { number: 1, state: "ready", paths: [], isCapped: false };

function names(typed: string): string[] {
  return commandRows(COMMANDS, typed).map(({ name }) => name);
}

test("commands that begin with the letters stand first, in any case", () => {
  expect(names("RE")).toEqual(["/review", "/preview"]);
  expect(names("ПЛ")).toEqual(["/план"]);
  expect(names("")).toHaveLength(COMMANDS.length);
  expect(names("none")).toEqual([]);
  expect(commandRows(COMMANDS, "rev")[0]?.detail).toBe("About review");
});

test("a path with any blank in it is written in quotes", () => {
  expect(writtenPath("src/rows.ts")).toBe("@src/rows.ts");
  expect(writtenPath("звіт за рік.txt")).toBe('@"звіт за рік.txt"');
  expect(writtenPath("a\u00a0b.txt")).toBe('@"a\u00a0b.txt"');
});

test("a file shows its name first and then its folder", () => {
  expect(fileRow("src/list/rows.ts")).toMatchObject({ name: "rows.ts", detail: "src/list" });
  expect(fileRow("notes.txt")).toMatchObject({ name: "notes.txt", detail: "" });
});

test("the note under the files", () => {
  const paths = ["a.ts"];

  expect(noteOf(WORD, { ...FOUND, state: "reading" }, false)).toBe(READING);
  expect(noteOf(WORD, FOUND, true)).toBe(NO_MATCH);
  expect(noteOf(WORD, FOUND, false)).toBeNull();
  expect(noteOf(WORD, { ...FOUND, paths, isCapped: true }, true)).toBe(CAPPED);
  expect(noteOf(WORD, { ...FOUND, paths }, true)).toBeNull();
  expect(noteOf({ ...WORD, source: "commands" }, FOUND, true)).toBeNull();
});

test("what a command expects shows until something is typed", () => {
  expect(hintOf("/review ", COMMANDS)).toBe("[branch]");
  expect(hintOf("/review", COMMANDS)).toBeNull();
  expect(hintOf("/review now", COMMANDS)).toBeNull();
  expect(hintOf("/compact ", COMMANDS)).toBeNull();
});
