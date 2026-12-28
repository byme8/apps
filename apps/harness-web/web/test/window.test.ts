import { beforeEach, expect, test, vi } from "vitest";

import type { Intent } from "../src/link/types";

const own = new EventTarget();
const answers: (() => void)[] = [];
const called: Array<Intent | string> = [];

vi.stubGlobal("window", own);

vi.mock("@tauri-apps/api/core", () => ({
  Channel: class {},
  invoke: (command: string, given: { intent: Intent }) => {
    called.push(command === "intend" ? given.intent : command);

    return new Promise<void>((answered) => answers.push(answered));
  },
}));

const { byWindow } = await import("../src/link/window");
const { intend, upload } = byWindow();
const again: Intent = { kind: "again" };
const quit: Intent = { kind: "quit" };
const paste: Intent = { kind: "paste" };

async function answer(): Promise<void> {
  answers.shift()?.();
  await new Promise((done) => setTimeout(done));
}

beforeEach(() => {
  called.length = 0;
});

test("the next intent goes when the one before it is answered", async () => {
  intend(again);
  intend(quit);
  expect(called).toEqual([again]);

  await answer();
  expect(called).toEqual([again, quit]);

  await answer();
  intend(paste);
  expect(called).toEqual([again, quit, paste]);
  await answer();
});

test("bytes wait for the intents before them and hold up none after them", async () => {
  intend(again);
  void upload({ thread: 1, number: 1, bytes: new ArrayBuffer(1) });
  intend(quit);
  expect(called).toEqual([again]);

  await answer();
  expect(called).toHaveLength(3);
  expect(called).toEqual(expect.arrayContaining([again, "upload", quit]));

  await answer();
  await answer();
});

test("a page that goes away waits for no answer", () => {
  intend(again);
  intend(quit);
  own.dispatchEvent(new Event("pagehide"));
  intend(paste);

  expect(called).toEqual([again, quit, paste]);
});
