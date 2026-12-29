import { beforeEach, expect, test, vi } from "vitest";

class Frame {
  readonly blur = vi.fn();
}

const focused = vi.hoisted((): { place: unknown } => ({ place: null }));
const focusMessage = vi.hoisted(() => vi.fn());
const goBack = vi.hoisted(() => vi.fn());

vi.mock("../../src/shell/places", () => ({ focusMessage, goBack }));

vi.stubGlobal("HTMLIFrameElement", Frame);

vi.stubGlobal("document", {
  querySelector: () => null,
  get activeElement() {
    return focused.place;
  },
});

vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener: () => undefined }));
vi.stubGlobal("navigator", { platform: "MacIntel", userAgent: "Macintosh" });

vi.mock("../../src/link/carrier", () => ({
  carrier: { subscribe: () => undefined, intend: () => undefined },
}));

class Element {
  constructor(private readonly isInside: boolean) {}

  closest(): Element | null {
    return this.isInside ? this : null;
  }
}

vi.stubGlobal("Element", Element);

let press: (event: object) => void = () => undefined;

vi.stubGlobal("window", {
  focus: () => undefined,
  addEventListener: (_: string, listener: typeof press) => (press = listener),
  removeEventListener: () => undefined,
});

const { guardKeys } = await import("../../src/limits/guard");

const { closeUsage, isUsageOpen, leaveUsage, openUsage, toggleUsage } =
  await import("../../src/limits/open");

const { NOTHING } = await import("../../src/link/apply");
const { useSeen } = await import("../../src/link/store");

function pressed(key: string, over: object = {}, isInside = true) {
  const event = {
    key,
    code: "",
    altKey: false,
    ctrlKey: false,
    metaKey: false,
    shiftKey: false,
    target: new Element(isInside),
    preventDefault: vi.fn(),
    stopPropagation: vi.fn(),
    ...over,
  };

  press(event);

  return {
    goesOn: event.stopPropagation.mock.calls.length === 0,
    isPrevented: event.preventDefault.mock.calls.length > 0,
  };
}

function goesOn(...how: Parameters<typeof pressed>): boolean {
  return pressed(...how).goesOn;
}

beforeEach(() => {
  useSeen.setState({ dialog: null });
  openUsage();
  guardKeys();
});

test("of the app's keys only usage, settings, quit and reload go on", () => {
  const command = { metaKey: true };

  expect(["u", ",", "q", "r"].map((key) => goesOn(key, command))).toEqual(Array(4).fill(true));
  expect(["n", "b", "k", "c"].map((key) => goesOn(key, command))).toEqual(Array(4).fill(false));
  expect(goesOn("Tab", { ctrlKey: true })).toBe(false);
});

test("keys that move and press go on inside the view only, and typing never does", () => {
  expect(["Enter", " ", "ArrowDown", "Tab"].map((key) => goesOn(key))).toEqual(Array(4).fill(true));
  expect(["Enter", "ArrowDown"].map((key) => goesOn(key, {}, false))).toEqual([false, false]);
  expect(pressed("Tab", {}, false)).toEqual({ goesOn: false, isPrevented: true });
  expect(goesOn("a")).toBe(false);
});

test("nothing behind the view is selected, and copying stays the system's", () => {
  const command = { metaKey: true };

  expect(pressed("a", command)).toEqual({ goesOn: false, isPrevented: true });
  expect(pressed("ф", { ...command, code: "KeyA" }).isPrevented).toBe(true);
  expect(pressed("c", command)).toEqual({ goesOn: false, isPrevented: false });
});

test("letters typed before the view has the focus do not reach the field behind it", () => {
  expect(pressed("a", {}, false)).toEqual({ goesOn: false, isPrevented: true });
  expect(pressed("Enter", {}, false)).toEqual({ goesOn: false, isPrevented: true });
});

test("Escape closes the view and nothing below it", () => {
  expect(goesOn("Escape")).toBe(false);
  expect(isUsageOpen()).toBe(false);
});

test("a question of the core above the view gets Escape, and the view stays", () => {
  useSeen.setState({ dialog: {} as NonNullable<typeof NOTHING.dialog> });

  expect(goesOn("Escape")).toBe(true);
  expect(isUsageOpen()).toBe(true);
});

test("the key of the view opens and closes it", () => {
  toggleUsage();
  expect(isUsageOpen()).toBe(false);
  toggleUsage();
  expect(isUsageOpen()).toBe(true);
});

test("the focus goes back to its place, and from a page to the message box", () => {
  leaveUsage();
  expect([goBack.mock.calls.length, focusMessage.mock.calls.length]).toEqual([1, 0]);

  closeUsage();
  const page = new Frame();

  focused.place = page;
  openUsage();
  expect(page.blur).toHaveBeenCalledTimes(1);
  leaveUsage();
  expect([goBack.mock.calls.length, focusMessage.mock.calls.length]).toEqual([1, 1]);
});
