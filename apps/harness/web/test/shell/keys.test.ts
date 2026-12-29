import { expect, test, vi } from "vitest";

vi.stubGlobal("document", { querySelector: () => null });
vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener: () => undefined }));

vi.mock("../../src/link/carrier", () => ({
  carrier: { subscribe: () => undefined, intend: () => undefined },
}));

const { actOf, provide, act } = await import("../../src/shell/keys");
const { fitted } = await import("../../src/shell/Divider");

const NONE = { code: "", altKey: false, ctrlKey: false, metaKey: false, shiftKey: false };
const CMD = { metaKey: true };
const CTRL = { ctrlKey: true };

test("the letters go with Cmd on a Mac and with Ctrl elsewhere", () => {
  const letters = { n: "new", b: "threads", q: "quit", r: "reload" };

  for (const [key, act] of Object.entries(letters)) {
    expect(actOf({ ...NONE, ...CMD, key }, true)).toBe(act);
    expect(actOf({ ...NONE, ...CTRL, key }, false)).toBe(act);
    expect(actOf({ ...NONE, ...CTRL, key }, true)).toBeNull();
    expect(actOf({ ...NONE, ...CMD, key }, false)).toBeNull();
    expect(actOf({ ...NONE, key }, true)).toBeNull();
  }
});

test("a layout without Latin letters keeps the keys", () => {
  expect(actOf({ ...NONE, ...CMD, key: "т", code: "KeyN" }, true)).toBe("new");
  expect(actOf({ ...NONE, ...CMD, key: "и", code: "KeyB" }, true)).toBe("threads");
});

test("Ctrl walks between threads on every system", () => {
  for (const mac of [true, false]) {
    expect(actOf({ ...NONE, ...CTRL, key: "Tab" }, mac)).toBe("earlier");
    expect(actOf({ ...NONE, ...CTRL, key: "PageDown" }, mac)).toBe("next");
    expect(actOf({ ...NONE, ...CTRL, key: "PageUp" }, mac)).toBe("previous");
  }
});

test("a key with one more key held is not taken, but no way reloads the page", () => {
  expect(actOf({ ...NONE, ...CMD, shiftKey: true, key: "N" }, true)).toBeNull();
  expect(actOf({ ...NONE, ...CMD, altKey: true, key: "n" }, true)).toBeNull();
  expect(actOf({ ...NONE, ...CTRL, shiftKey: true, key: "Tab" }, true)).toBeNull();
  expect(actOf({ ...NONE, ...CMD, shiftKey: true, key: "R" }, true)).toBe("reload");
});

test("the keys of details, terminal, settings, usage and settling have a name", () => {
  expect(actOf({ ...NONE, ...CMD, shiftKey: true, key: "B" }, true)).toBe("details");
  expect(actOf({ ...NONE, ...CMD, shiftKey: true, key: "S" }, true)).toBe("settle");
  expect(actOf({ ...NONE, ...CMD, key: "s" }, true)).toBeNull();
  expect(actOf({ ...NONE, ...CMD, key: "," }, true)).toBe("settings");
  expect(actOf({ ...NONE, ...CMD, key: "u" }, true)).toBe("usage");
  expect(actOf({ ...NONE, ...CTRL, key: "u" }, false)).toBe("usage");
  expect(actOf({ ...NONE, ...CTRL, key: "u" }, true)).toBeNull();
  expect(actOf({ ...NONE, ...CTRL, key: "`" }, true)).toBe("terminal");
  expect(actOf({ ...NONE, ...CTRL, key: "'", code: "Backquote" }, true)).toBe("terminal");
});

test("a name does what was provided for it until that is taken back", () => {
  const run = vi.fn();
  const takeBack = provide("details", run);

  act("details");
  takeBack();
  act("details");
  expect(run).toHaveBeenCalledTimes(1);
});

test("the width of the sidebar stays between its least and what the conversation leaves", () => {
  expect(fitted(100, 640)).toBe(208);
  expect(fitted(300.4, 640)).toBe(300);
  expect(fitted(900, 640)).toBe(640);
});
