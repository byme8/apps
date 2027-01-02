import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";
import { expect, test, vi } from "vitest";

import { isEnterRefused, lineAct, lineAt, refuseEnter } from "../../src/composer/keys";

const NONE = { altKey: false, ctrlKey: false, metaKey: false, shiftKey: false };
const TEXT = "one\ntwo\nthree";

function left(caret: number): string {
  const { start, end } = lineAt(TEXT, caret).taken;

  return TEXT.slice(0, start) + TEXT.slice(end);
}

test("the caret's line is taken with one break, whichever line it is", () => {
  expect(lineAt(TEXT, 5).copied).toBe("two\n");
  expect(left(0)).toBe("two\nthree");
  expect(left(5)).toBe("one\nthree");
  expect(left(TEXT.length)).toBe("one\ntwo");
  expect(lineAt("one", 1)).toEqual({ copied: "one\n", taken: { start: 0, end: 3 } });
});

test("the letter counts, or its key when the layout is not Latin", () => {
  const pressed = { ...NONE, key: "c", code: "KeyC", metaKey: true };

  expect(lineAct(pressed, true)).toBe("copy");
  expect(lineAct({ ...pressed, key: "ч", code: "KeyX" }, true)).toBe("cut");
  expect(lineAct({ ...pressed, key: "x", code: "KeyB" }, true)).toBe("cut");
  expect(lineAct({ ...pressed, shiftKey: true }, true)).toBeNull();
  expect(lineAct(pressed, false)).toBeNull();
  expect(lineAct({ ...pressed, metaKey: false, ctrlKey: true }, false)).toBe("copy");
});

test("keys of an input method are known in both orders", () => {
  expect(isOfInputMethod({ isComposing: true, keyCode: 13 })).toBe(true);
  expect(isOfInputMethod({ isComposing: false, keyCode: 229 })).toBe(true);
  expect(isOfInputMethod({ isComposing: false, keyCode: 13 })).toBe(false);
});

test("Enter counts only when it is pressed anew, and not while it is refused", () => {
  const now = vi.spyOn(performance, "now").mockReturnValue(1_000);

  refuseEnter(500);
  expect(isEnterRefused({ repeat: false })).toBe(true);
  now.mockReturnValue(2_000);
  expect(isEnterRefused({ repeat: true })).toBe(true);
  expect(isEnterRefused({ repeat: false })).toBe(false);
  expect(isEnterRefused({ repeat: true })).toBe(true);
  now.mockRestore();
});
