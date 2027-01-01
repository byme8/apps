import assert from "node:assert/strict";
import { test } from "node:test";

import { saidWith } from "../../support/codex/background";
import { startChild } from "../../support/codex/children";
import type { CodexRoom } from "../../support/codex/room";
import {
  type SymbolRoom,
  opensWithSymbols,
  runs,
  textOf,
  withSymbols,
} from "../../support/codex/symbols";

const LONG = 'await new Promise((done) => setTimeout(done, 500)); return "It is built.";';
const ENDLESS = "await new Promise((done) => setTimeout(done, 60_000));";

function tasks(room: CodexRoom): string[] {
  const list = room.all("tasks").at(-1)?.list ?? [];

  return list.map(({ id, kind, name, state }) => `${id} ${kind} ${name} ${state}`);
}

async function heard(room: SymbolRoom, kind: "keepSources" | "runEnded"): Promise<void> {
  while (room.app.of(kind).length === 0) {
    await room.next("harnessCall");
  }
}

async function begun(body: (room: SymbolRoom) => Promise<void>): Promise<void> {
  await withSymbols(async (room) => {
    await opensWithSymbols(room, "approve-for-me");
    await room.say();
    await body(room);
  });
}

test("a long worker goes on after its call, and wakes Codex with its report", async () => {
  await begun(async (room) => {
    const told = textOf(await runs(room, LONG, { call: "build-1" }));

    assert.doesNotMatch(told, /It is built/);
    await room.settled();
    assert.deepEqual(tasks(room), ["build-1 worker Build working"]);
    room.codex.endTurn();
    await room.next("turnEnded");
    await heard(room, "runEnded");

    const [{ run, name, report } = { name: "", report: "" }, ...more] = room.app.of("runEnded");

    assert.deepEqual([run, name, more.length], ["build-1", "Build", 0]);
    assert.match(report, /It is built/);
    assert.deepEqual(tasks(room), ["build-1 worker Build done"]);
    assert.equal(await saidWith(room, "Next"), "Next");
  });
});

test("a long worker of a sub-agent is waited for, and wakes nobody", async () => {
  await begun(async (room) => {
    startChild(room, "c1", "builder");
    await room.settled();
    assert.match(textOf(await runs(room, LONG, { agent: "c1" })), /It is built/);
    await room.settled();
    assert.deepEqual([tasks(room), room.app.of("runEnded")], [[], []]);
  });
});

test("a worker that goes on has its own Stop and then wakes nobody", async () => {
  await begun(async (room) => {
    await runs(room, ENDLESS, { call: "serve-1" });
    await room.settled();
    await room.call("stopTask", { task: "serve-1" });

    while (!tasks(room).includes("serve-1 worker Build stopped")) {
      await room.next("tasks");
    }

    room.codex.endTurn();
    await room.next("turnEnded");
    assert.equal(await saidWith(room, "Next"), "Next");
    assert.deepEqual(room.app.of("runEnded"), []);
  });
});

test("Stop ends a worker that is waited for", async () => {
  await begun(async (room) => {
    startChild(room, "c1", "builder");
    await room.settled();

    const waited = runs(room, ENDLESS, { agent: "c1" });

    await heard(room, "keepSources");
    await room.call("interrupt");
    assert.equal((await waited).body.result?.isError, true);
    await room.settled();
    assert.deepEqual([tasks(room), room.app.of("runEnded")], [[], []]);
  });
});
