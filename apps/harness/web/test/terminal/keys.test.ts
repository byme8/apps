import { expect, test } from "vitest";

import { escapeOf, keyOf } from "../../src/terminal/keys";

function pressed(keys: string, code = "") {
  const parts = keys.split("+");
  const key = parts.pop() ?? "";
  const has = (name: string): boolean => parts.includes(name);

  return {
    key,
    code,
    altKey: has("alt"),
    ctrlKey: has("ctrl"),
    metaKey: has("cmd"),
    shiftKey: has("shift"),
  };
}

test("copy and paste have their own keys, and Ctrl+C copies only a selection", () => {
  for (const keys of ["cmd+c", "ctrl+shift+C", "ctrl+Insert"]) {
    expect(keyOf(pressed(keys), false), keys).toBe("copy");
  }

  for (const keys of ["ctrl+v", "ctrl+shift+V", "shift+Insert"]) {
    expect(keyOf(pressed(keys), false), keys).toBe("paste");
  }

  expect(keyOf(pressed("ctrl+c"), true)).toBe("copy");
  expect(keyOf(pressed("ctrl+c"), false)).toBe("shell");
  expect(keyOf(pressed("ctrl+с", "KeyC"), true)).toBe("copy");
});

test("only Cmd and the key of the terminal belong to the app", () => {
  for (const keys of ["cmd+v", "cmd+n", "cmd+b", "cmd+,", "ctrl+`"]) {
    expect(keyOf(pressed(keys), false), keys).toBe("app");
  }

  for (const keys of ["ctrl+n", "ctrl+b", "ctrl+Tab", "Escape", "Tab", "alt+v", "a"]) {
    expect(keyOf(pressed(keys), false), keys).toBe("shell");
  }
});

test("keys that xterm keeps or says otherwise are said as in the old app", () => {
  const said: Record<string, string> = {
    "shift+PageUp": "\u001b[5;2~",
    "alt+PageDown": "\u001b[6;3~",
    "ctrl+PageUp": "\u001b[5;5~",
    "alt+Insert": "\u001b[2;3~",
    "ctrl+a": "\u0001",
    "ctrl+shift+Z": "\u001a",
    "ctrl+alt+b": "\u001b\u0002",
    "ctrl+/": "\u001f",
    "ctrl+2": "\u0000",
    "ctrl+[": "\u001b",
  };

  for (const [keys, bytes] of Object.entries(said)) {
    expect(escapeOf(pressed(keys)), keys).toBe(bytes);
  }

  expect(escapeOf(pressed("ctrl+ф", "KeyA"))).toBe("\u0001");
});

test("what xterm says right is left to it", () => {
  for (const keys of ["a", "PageUp", "Enter", "ArrowUp", "ctrl+ArrowUp", "alt+b", "F5"]) {
    expect(escapeOf(pressed(keys)), keys).toBeNull();
  }
});
