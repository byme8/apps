import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { test } from "node:test";

import { PROTOCOL_VERSION } from "../src/protocol";
import { Client, attempt } from "./support/client";
import { startServer } from "./support/server";

const NO_THREAD = { thread: 1 };

function bearer(token: string): Record<string, string> {
  return { authorization: `Bearer ${token}` };
}

test("a connection is refused without the token and with a wrong one", async () => {
  // TEST_POINT: R6, a local web page or another user must not be able to drive the agents
  const server = await startServer(["--fake"]);

  try {
    assert.equal(await attempt(server.port, {}), 401);
    assert.equal(await attempt(server.port, bearer("wrong")), 401);
    assert.equal(await attempt(server.port, bearer(server.token.slice(0, -1))), 401);
    assert.equal(await attempt(server.port, bearer(server.token)), 101);
  } finally {
    await server.stop();
  }
});

test("a connection with an Origin header is refused even with the token", async () => {
  // TEST_POINT: R6, a browser always sends Origin, so a web page cannot reach the server
  const server = await startServer(["--fake"]);

  try {
    const headers = { ...bearer(server.token), origin: "http://localhost:1234" };

    assert.equal(await attempt(server.port, headers), 403);
  } finally {
    await server.stop();
  }
});

test("a second client is refused while the first is connected", async () => {
  // TEST_POINT: D14, the server serves one client, the app that started it
  const server = await startServer(["--fake"]);
  const first = await Client.connect(server.port, server.token);

  try {
    assert.equal(await attempt(server.port, bearer(server.token)), 409);
    assert.equal(await attempt(server.port, bearer("wrong")), 401);
  } finally {
    first.close();
    await server.stop();
  }
});

test("the token is in no log line and not on the command line", async () => {
  // TEST_POINT: R6, the token is never in a log or in a process list
  const server = await startServer(["--fake"]);
  const client = await Client.connect(server.port, server.token);

  try {
    client.sendRaw("not json");
    await client.call("hello", { version: PROTOCOL_VERSION });
    await client.send("nothing", NO_THREAD);
    await client.send("prompt", NO_THREAD);

    const listed = execFileSync("ps", ["-o", "command=", "-p", String(server.pid)]).toString();

    assert.ok(!listed.includes(server.token));
  } finally {
    client.close();
    await server.stop();
  }

  assert.ok(server.logs.length > 0);
  assert.ok(!server.logs.join("\n").includes(server.token));
});
