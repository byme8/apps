import { expect, test, vi } from "vitest";

import type { PressedKey } from "../../src/page/messages";

vi.mock("../../src/shell/keys", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener: () => undefined }));
  vi.stubGlobal("navigator", { platform: "MacIntel", userAgent: "Mac" });
  vi.stubGlobal("window", new EventTarget());

  return vi.importActual("../../src/shell/keys");
});

vi.mock("../../src/link/carrier", () => ({ carrier: {} }));

const { nameOf } = await import("../../src/page/keys");

function pressed(keys: string): PressedKey {
  const parts = keys.split("+");
  const key = parts.at(-1) ?? "";
  const code = key.length === 1 && /[a-z]/i.test(key) ? `Key${key.toUpperCase()}` : key;
  const has = (name: string): boolean => parts.slice(0, -1).includes(name);

  return {
    key,
    code,
    ctrl: has("Ctrl"),
    meta: has("Cmd"),
    shift: has("Shift"),
    alt: has("Alt"),
  };
}

const HEARD = {
  "Ctrl+Tab": "earlier",
  "Ctrl+PageDown": "next",
  "Ctrl+PageUp": "previous",
  "Cmd+b": "threads",
  "Cmd+Shift+b": "details",
  "Ctrl+`": "terminal",
  "Cmd+,": "settings",
  "Cmd+u": "usage",
  Escape: "leave",
};

test.each(Object.entries(HEARD))("%s works from a page", (keys, name) => {
  expect(nameOf(pressed(keys))).toBe(name);
});

const DROPPED = [
  "1",
  "Enter",
  "Alt+1",
  "Shift+Escape",
  "Cmd+Backspace",
  "Cmd+Shift+s",
  "Cmd+Shift+u",
  "Cmd+n",
  "Cmd+q",
  "Cmd+r",
  "Cmd+k",
  "F2",
];

test.each(DROPPED)("%s does nothing from a page", (keys) => {
  expect(nameOf(pressed(keys))).toBeUndefined();
});
