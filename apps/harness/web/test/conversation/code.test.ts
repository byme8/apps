import { rowsOf } from "@nobs/ui-kit-web/diff-file";
import { bundledLanguages, languageOf, languageOfFence } from "@nobs/ui-kit-web/languages";
import { expect, test } from "vitest";

import { type DiffPart, fileOf } from "../../src/code/files";
import { forget, keep, knownOf } from "../../src/code/known";
import { keptFor, linesOf } from "../../src/code/spans";
import { DIFF } from "../scenes";

const part = DIFF as DiffPart;

test("a language is found by name, extension, path and fence", () => {
  expect(languageOf("rust")).toBe("rust");
  expect(languageOf("src/a.rs")).toBe("rust");
  expect(languageOf("C:\\code\\A.CS")).toBe("csharp");
  expect(languageOf("Cargo.lock")).toBe("toml");
  expect(languageOfFence("tsx {1,2}")).toBe("tsx");
  expect(languageOfFence("console")).toBe("bash");
});

test("a language that is not in the list stays plain", () => {
  expect(languageOf("cobol")).toBeUndefined();
  expect(languageOf("")).toBeUndefined();
  expect(languageOfFence("")).toBeUndefined();
  expect(fileOf({ ...part, path: "a.cob" })?.lang).toBe("text");
});

test("every language of the list can be loaded", async () => {
  for (const load of Object.values(bundledLanguages)) {
    expect((await load()).default.length).toBeGreaterThan(0);
  }
});

test("a line that did not change keeps its colours", () => {
  const spans = [[{ text: "a", color: "red" }], [{ text: "b", color: "blue" }]];

  expect(keptFor("a\nbc\nd", "a\nb", spans)).toEqual([spans[0], undefined, undefined]);
  expect(linesOf("a\r\nb\n")).toEqual(["a", "b", ""]);
});

test("colours are forgotten, oldest first, when they grow too many", () => {
  const long = "x".repeat(900_000);

  keep(`1${long}`, "rust", []);
  keep(`2${long}`, "rust", []);
  keep(`3${long}`, "rust", []);

  expect(knownOf(`1${long}`, "rust")).toBeUndefined();
  expect(knownOf(`3${long}`, "rust")).toEqual([]);

  forget(`3${long}`, "rust");
  expect(knownOf(`3${long}`, "rust")).toBeUndefined();
});

test("a patch becomes a change of one file, with the rest to unfold only with both sides", () => {
  const whole = fileOf(part);

  expect(whole).toMatchObject({ name: part.path, type: "change", isPartial: false, lang: "rust" });
  expect(whole && rowsOf(whole)).toBe(6);
  expect(fileOf({ ...part, sides: null })?.isPartial).toBe(true);
  expect(fileOf({ ...part, patch: null })).toBeUndefined();
});
