import { expect, test } from "vitest";

import { digitOf, isEnter, stepOf } from "../../src/requests/keys";

const NONE = { altKey: false, ctrlKey: false, metaKey: false, shiftKey: false };
const pressed = { ...NONE, key: "2", code: "Digit2", isComposing: false, keyCode: 50 };
const entered = { key: "Enter", shiftKey: false, isComposing: false, keyCode: 13 };

test("a digit alone counts outside a text field, and is text inside one", () => {
  expect(digitOf(pressed, false)).toBe(2);
  expect(digitOf({ ...pressed, code: "Numpad2" }, false)).toBe(2);
  expect(digitOf(pressed, true)).toBeUndefined();
});

test("with Option the key counts, not the letter that it types", () => {
  const withOption = { ...pressed, altKey: true, key: "\u2122" };

  expect(digitOf(withOption, true)).toBe(2);
  expect(digitOf(withOption, false)).toBeUndefined();
  expect(digitOf({ ...withOption, code: "Digit0" }, true)).toBeUndefined();
  expect(digitOf({ ...withOption, isComposing: true }, true)).toBeUndefined();
  expect(digitOf({ ...withOption, keyCode: 229 }, true)).toBeUndefined();
});

test("no other key held down makes a digit count", () => {
  for (const held of ["ctrlKey", "metaKey", "shiftKey"]) {
    expect(digitOf({ ...pressed, [held]: true }, false)).toBeUndefined();
    expect(digitOf({ ...pressed, altKey: true, [held]: true }, true)).toBeUndefined();
  }
});

test("Enter that confirms a composed word sends nothing, before and after its end", () => {
  expect(isEnter(entered)).toBe(true);
  expect(isEnter({ ...entered, isComposing: true })).toBe(false);
  expect(isEnter({ ...entered, keyCode: 229 })).toBe(false);
  expect(isEnter({ ...entered, shiftKey: true })).toBe(false);
});

test("the arrows go to both sides", () => {
  const keys = ["ArrowUp", "ArrowLeft", "ArrowDown", "ArrowRight", "a"];

  expect(keys.map(stepOf)).toEqual([-1, -1, 1, 1, undefined]);
});
