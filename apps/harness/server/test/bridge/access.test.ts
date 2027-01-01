import assert from "node:assert/strict";
import { networkInterfaces } from "node:os";
import { test } from "node:test";

import { type CodexRoom, THREAD, withCodex } from "../support/codex/room";
import { type Way, answerCall, post, rpc, useTool, wayTo, waysIn } from "../support/codex/tools";

const OTHER = 2;
const LARGEST_BYTES = 32 * 1024 * 1024;

function withSecret({ url }: Way, headers: Record<string, string>): Way {
  return { url, headers };
}

function at({ url, headers }: Way, path: string): Way {
  return { url: new URL(path, url).href, headers };
}

async function statusOf(way: Way): Promise<number> {
  return (await rpc(way, "tools/list")).status;
}

function nothingArrived(room: CodexRoom): void {
  const arrived = room.client.events.filter(({ event }) => {
    return event === "harnessCall" || event === "lookUp";
  });

  assert.deepEqual(arrived, []);
}

test("only the secret of a living session opens the bridge", async () => {
  await withCodex(async (room) => {
    await room.open();

    const way = wayTo(room);
    const secret = way.headers.Authorization ?? "";

    assert.match(way.url, /^http:\/\/127\.0\.0\.1:\d+\/harness$/);
    assert.match(secret, /^Bearer [\w-]{43}$/);
    assert.equal(await statusOf(way), 200);

    const stop = { name: "stop_thread", arguments: { thread: 1 } };

    for (const headers of [
      {},
      { Authorization: "Bearer " },
      { Authorization: "Bearer wrong" },
      { Authorization: `Bearer ${"A".repeat(43)}` },
      { Authorization: secret.slice("Bearer ".length) },
      { Authorization: secret.slice(0, -1) },
      { Authorization: `${secret}A` },
      { Authorization: `Bearer ${room.server.token}` },
    ]) {
      const { status } = await useTool(withSecret(way, headers), stop);

      assert.equal(status, 401, JSON.stringify(headers));
    }

    nothingArrived(room);
  });
});

test("the secret ends with its session, and a resumed one has a new secret", async () => {
  await withCodex(async (room) => {
    const session = { session: "codex-thread", mark: "turn-1", sent: [] };

    room.codex.answers["thread/turns/list"] = () => ({ data: [{ id: "turn-1", items: [] }] });
    await room.open();

    const old = wayTo(room);

    await room.call("close");
    assert.equal(await statusOf(old), 401);

    await room.resume(session);

    const [resumed] = room.codex.requests("thread/resume");
    const { harness: way } = waysIn(resumed);

    assert.ok(way);
    assert.notEqual(way.headers.Authorization, old.headers.Authorization);
    assert.equal(await statusOf(way), 200);
    assert.equal(await statusOf(old), 401);

    room.codex.order({ exit: 1 });
    await room.next("failed");
    assert.equal(await statusOf(way), 401);
  });
});

test("the bridge cannot be reached from another machine", async () => {
  await withCodex(async (room) => {
    await room.open();

    const { url, headers } = wayTo(room);
    const { host, port } = new URL(url);
    const all = Object.values(networkInterfaces()).flatMap((addresses) => addresses ?? []);
    const outer = all.filter(({ family, internal }) => family === "IPv4" && !internal);

    for (const { address } of outer) {
      const way = { url: `http://${address}:${port}/harness`, headers: { ...headers, Host: host } };

      await assert.rejects(statusOf(way), { code: "ECONNREFUSED" });
    }
  });
});

test("a page in a browser gets nothing, even with the secret", async () => {
  await withCodex(async (room) => {
    await room.open();

    const way = wayTo(room);
    const { port } = new URL(way.url);

    for (const headers of [
      { Host: `localhost:${port}` },
      { Host: `evil.example:${port}` },
      { Host: "127.0.0.1" },
      { Origin: "http://evil.example" },
      { Origin: "null" },
      { Origin: `http://127.0.0.1:${port}` },
    ]) {
      const { status } = await post(way, { headers, body: "{}" });

      assert.equal(status, 403, JSON.stringify(headers));
    }

    nothingArrived(room);
  });
});

test("each secret reaches its own thread, whatever the call says about itself", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.open(OTHER);

    const ways = [wayTo(room), wayTo(room, "harness", 1)];

    assert.notEqual(ways[0]?.headers.Authorization, ways[1]?.headers.Authorization);

    for (const [index, thread] of [THREAD, OTHER].entries()) {
      const meta = { threadId: String(OTHER - index), thread: OTHER - index, callId: "c" };
      const way = ways[index] as Way;
      const answer = useTool(way, { name: "stop_thread", arguments: { thread: 9 }, _meta: meta });

      assert.deepEqual(await answerCall(room, thread), { kind: "stopThread", thread: 9 });
      assert.equal((await answer).body.result?.content?.[0]?.text, "Done.");
    }

    const calls = room.client.events.filter(({ event }) => event === "harnessCall");

    assert.deepEqual(
      calls.map(({ thread }) => thread),
      [THREAD, OTHER],
    );
  });
});

test("a call that does not say who made it is answered as well", async () => {
  await withCodex(async (room) => {
    await room.open();

    const way = wayTo(room);

    for (const meta of [undefined, {}, { callId: 7, threadId: null }]) {
      const answer = useTool(way, { name: "stop_thread", arguments: { thread: 9 }, _meta: meta });

      await answerCall(room, THREAD);
      assert.equal((await answer).body.result?.isError, false);
    }
  });
});

test("what the bridge does not serve is refused, and it serves on", async () => {
  await withCodex(async (room) => {
    await room.open();

    const way = wayTo(room);

    for (const path of ["/", "/harness/", "/harness?x=1", "/other", "/harness_2"]) {
      assert.equal(await statusOf(at(way, path)), 404, path);
    }

    for (const method of ["GET", "DELETE", "PUT", "OPTIONS"]) {
      assert.equal((await post(way, { method })).status, 405, method);
    }

    assert.equal((await post(way, { body: "no json" })).status, 400);
    assert.equal((await post(way, { body: "" })).status, 400);
    assert.equal((await post(way, { body: Buffer.alloc(LARGEST_BYTES + 1, " ") })).status, 413);
    assert.equal((await rpc(way, "tools/invented")).body.error?.code, -32_601);

    const unknown = await useTool(way, { name: "invented", arguments: {} });

    assert.ok(unknown.body.error ?? unknown.body.result?.isError);
    nothingArrived(room);
    assert.equal(await statusOf(way), 200);
  });
});
