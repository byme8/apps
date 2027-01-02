import assert from "node:assert/strict";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { canFork, usualSpeed } from "../../src/providers/fake/environment";
import { fakeProvider } from "../../src/providers/fake/index";
import { Library } from "../../src/providers/fake/library";
import { FIRST, SECOND } from "../../src/providers/fake/persona";
import { providersFor } from "../../src/providers/index";
import { inRoom, open } from "../support/room";

const OPEN_MS = 700;
const SLOW_MS = 2_900;
const SLOW_LIMIT_MS = 10_000;

type Values = Record<string, string>;

async function having<Told>(values: Values, body: () => Told): Promise<Awaited<Told>> {
  const before = { ...process.env };

  Object.assign(process.env, values);

  try {
    return await body();
  } finally {
    for (const name of Object.keys(values)) {
      if (before[name] === undefined) {
        delete process.env[name];
      } else {
        process.env[name] = before[name];
      }
    }
  }
}

function provider(persona: typeof FIRST, sessions?: string) {
  return fakeProvider({ sessions, hasConsole: false }, persona, new Library(undefined));
}

test("the usual speed is the one of the variable, else the real one", async () => {
  for (const speed of ["slow", "real", "fast"]) {
    assert.equal(await having({ HARNESS_FAKE_SPEED: speed }, usualSpeed), speed);
  }

  assert.equal(await having({ HARNESS_FAKE_SPEED: "soon" }, usualSpeed), "real");
});

test("each fake agent is ready, missing, old or unusable as its variable says", async () => {
  const kinds = { ready: "ready", missing: "missing", old: "tooOld", unusable: "unusable" };

  for (const [way, kind] of Object.entries(kinds)) {
    const first = { HARNESS_FAKE_FIRST: way, HARNESS_FAKE_SECOND: "ready" };
    const second = { HARNESS_FAKE_FIRST: "ready", HARNESS_FAKE_SECOND: way };

    const states = () =>
      Promise.all([FIRST, SECOND].map(async (one) => (await provider(one).readiness()).kind));

    assert.deepEqual(await having(first, states), [kind, "ready"]);
    assert.deepEqual(await having(second, states), ["ready", kind]);
  }
});

test("a fake agent can copy a conversation unless the variable names it", async () => {
  const both = () => ["fake", "second-fake"].map(canFork);

  const without = (ids: string) => having({ HARNESS_FAKE_WITHOUT_FORK: ids }, both);

  assert.deepEqual(both(), [true, true]);
  assert.deepEqual(await without("fake"), [false, true]);
  assert.deepEqual(await without("x,second-fake"), [true, false]);
});

test("every real agent can copy a conversation", () => {
  const able = providersFor([]).filter(({ definition }) => definition.forking);

  assert.equal(able.length, providersFor([]).length);
});

test("a session opens after the time of the variable", async () => {
  await having({ HARNESS_FAKE_OPEN_MS: String(OPEN_MS) }, () => {
    return inRoom(async (room) => {
      const begun = performance.now();

      await open(room, 1);
      assert.ok(performance.now() - begun >= OPEN_MS);
    });
  });
});

async function smallWith(way: string, longest = OPEN_MS): Promise<unknown> {
  const folder = await mkdtemp(join(tmpdir(), "harness-test-ways-"));
  const text = "<conversation>\n[1] User:\nHello\n</conversation>";

  try {
    return await having({ HARNESS_FAKE_SMALL: way }, async () => {
      const signal = AbortSignal.timeout(longest);
      const small = provider(FIRST, folder).small;

      return small?.answer({ instructions: "", text, form: {}, signal });
    });
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
}

test("the small model answers, or fails, as its variable says", async () => {
  const answered = JSON.stringify(await smallWith("answer"));

  assert.match(answered, /"text":"\[1\] Hello"/);
  assert.deepEqual(await smallWith("wrong"), { segments: [{ from: 0, topic: 1 }], topics: [] });
  await assert.rejects(smallWith("fail"), /small model failed, as it was asked to/);
  await assert.rejects(smallWith("refuse"), /small model refused, as it was asked to/);
  await assert.rejects(smallWith("limit"), /usage limit is reached/);
  await assert.rejects(smallWith("never"), /timed out/);

  const begun = performance.now();

  assert.equal(JSON.stringify(await smallWith("slow", SLOW_LIMIT_MS)), answered);
  assert.ok(performance.now() - begun >= SLOW_MS);
});

test("the small model has the room of the variable", async () => {
  const room = () => provider(FIRST).definition.smallRoom;

  assert.equal(await having({ HARNESS_FAKE_ROOM: "900" }, room), 900);
  assert.equal(await having({ HARNESS_FAKE_ROOM: "none" }, room), 240_000);
});
