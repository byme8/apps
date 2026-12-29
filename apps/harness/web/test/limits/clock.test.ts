import { afterEach, beforeEach, expect, test, vi } from "vitest";

import type { AllLimits } from "../../src/link/types";

type Follow = (tell: () => void) => () => void;

const RESET = new Date(2026, 11, 29, 15, 0).getTime();

const followed = vi.hoisted((): { follow?: Follow; read?: () => number } => ({}));

vi.mock("react", async (load) => ({
  ...(await load<object>()),
  useSyncExternalStore: (follow: Follow, read: () => number) => {
    Object.assign(followed, { follow, read });

    return read();
  },
}));

vi.mock("../../src/link/carrier", () => ({
  carrier: { subscribe: () => undefined, intend: () => undefined },
}));

const { useNow: readNow } = await import("../../src/limits/clock");
const { resetsIn } = await import("../../src/limits/time");
const { useSeen } = await import("../../src/link/store");

const WEEK = {
  id: "week",
  kind: "weekly",
  label: "Weekly",
  used: 60,
  resetsAt: RESET,
  minutes: null,
  model: null,
} as const;

let release = (): void => undefined;

function opensAt(at: number): void {
  vi.setSystemTime(at);
  readNow();
  release = followed.follow?.(() => undefined) ?? release;
}

function shown(): string | null {
  return resetsIn(WEEK, followed.read?.() ?? 0);
}

beforeEach(() => void vi.useFakeTimers());

afterEach(() => {
  release();
  vi.useRealTimers();
});

test("the time to a reset on a full minute is right when the view opens and at each minute", () => {
  opensAt(RESET - 90_000);
  expect(shown()).toBe("resets in 1m");
  vi.advanceTimersByTime(31_000);
  expect(shown()).toBe("Resets momentarily");
  vi.advanceTimersByTime(60_000);
  expect(shown()).toBe("resets now");
});

test("new limits are shown with the time at which they came", () => {
  opensAt(RESET - 119_000);
  expect(shown()).toBe("resets in 1m");
  vi.setSystemTime(RESET - 59_500);
  useSeen.setState({ limits: { server: "running", agents: [] } satisfies AllLimits });
  expect(shown()).toBe("Resets momentarily");
});
