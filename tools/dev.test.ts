import { expect, test } from "bun:test";
import { splitShotArgs } from "./dev";

// TEST_POINT: without `--` nothing may reach the app, or the app would receive shot.ts flags.
test("no separator gives shot args only", () => {
  expect(splitShotArgs(["--out", "a.png"])).toEqual({ shotArgs: ["--out", "a.png"], appArgs: [] });
});

// TEST_POINT: args before `--` go to shot.ts and args after go to the app, split at the first separator.
test("separator splits shot args from app args", () => {
  expect(splitShotArgs(["--out", "a.png", "--", "--scan", "x"])).toEqual({
    shotArgs: ["--out", "a.png"],
    appArgs: ["--scan", "x"],
  });
});

// TEST_POINT: a leading `--` means shot.ts gets no args of its own and everything goes to the app.
test("leading separator passes everything to the app", () => {
  expect(splitShotArgs(["--", "a"])).toEqual({ shotArgs: [], appArgs: ["a"] });
});

// TEST_POINT: a trailing `--` is valid and yields no app args instead of throwing.
test("trailing separator gives empty app args", () => {
  expect(splitShotArgs(["x", "--"])).toEqual({ shotArgs: ["x"], appArgs: [] });
});

// TEST_POINT: empty input must not throw.
test("empty input gives empty parts", () => {
  expect(splitShotArgs([])).toEqual({ shotArgs: [], appArgs: [] });
});
