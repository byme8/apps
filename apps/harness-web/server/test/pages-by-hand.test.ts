import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { mkdir, mkdtemp, readFile, readdir, realpath, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import { test } from "node:test";

import { PROTOCOL_VERSION } from "../src/protocol";
import { readAct } from "../src/providers/fake/script/read";
import { Client, Refused, dataOf } from "./support/client";
import { type Running, startServer } from "./support/server";

type Desk = { client: Client; server: Running; root: string };

const BY_HAND = join(tmpdir(), "harness-by-hand");
const THREAD = 1;
const NO_PROCESS = 999_999_999;

async function atConsole(root: string, body: (desk: Desk) => Promise<void>): Promise<void> {
  const kept = ["--scenarios", join(root, "scenarios"), "--sessions", join(root, "sessions")];
  const server = await startServer(["--fake", "--console", ...kept]);
  let client: Client | undefined;

  try {
    client = await Client.connect(server.port, server.token);
    await client.call("hello", { version: PROTOCOL_VERSION });
    await client.call("create", { thread: THREAD, harness: "fake", folder: root });
    await body({ client, server, root });
  } finally {
    client?.close();
    await server.stop();
  }
}

async function inFolder(body: (root: string) => Promise<void>): Promise<void> {
  const root = await mkdtemp(join(await realpath(tmpdir()), "harness-by-hand-test-"));

  try {
    await body(root);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
}

function act({ client }: Desk, what: object): Promise<unknown> {
  return client.call("act", { thread: THREAD, act: what, speed: "fast" });
}

async function shown({ client }: Desk, answer: { text: string; failed: boolean }) {
  const { call, what } = dataOf(await client.next(THREAD, "harnessCall"), "harnessCall");

  await client.call("called", { thread: THREAD, call, ...answer });
  assert.equal(what.kind, "showPage");

  return what.kind === "showPage" ? what : undefined;
}

const SHOWN = { text: "Shown.", failed: false };

test("a page by hand is a call of the agent, and what Harness refuses is refused", async () => {
  await inFolder((root) =>
    atConsole(root, async (desk) => {
      const done = act(desk, { do: "page", title: "Times", html: "<p>1</p>" });

      assert.deepEqual(await shown(desk, SHOWN), {
        kind: "showPage",
        title: "Times",
        html: "<p>1</p>",
      });

      await done;

      const refused = assert.rejects(
        act(desk, { do: "page", title: "", html: "" }),
        (error) => error instanceof Refused && error.message === "Give the page a title.",
      );

      await shown(desk, { text: "Give the page a title.", failed: true });
      await refused;
    }),
  );
});

test("the source of a page is changed, and its folder goes with the session", async () => {
  await inFolder((root) =>
    atConsole(root, async (desk) => {
      const change = { do: "changeFile", file: "chart", html: "<p>2</p>" };

      await assert.rejects(act(desk, change), /Show a page from this file first/);

      const done = act(desk, { do: "page", title: "Times", html: "<p>1</p>", file: "chart" });
      const path = (await shown(desk, SHOWN))?.path ?? "";

      await done;
      assert.equal(basename(path), "chart.html");
      assert.equal(dirname(dirname(path)), join(BY_HAND, String(desk.server.pid)));
      assert.equal(await readFile(path, "utf8"), "<p>1</p>");
      await act(desk, change);
      assert.equal(await readFile(path, "utf8"), "<p>2</p>");
      await desk.client.call("close", { thread: THREAD });
      assert.equal(existsSync(join(BY_HAND, String(desk.server.pid))), false);
    }),
  );
});

test("a saved scenario with a page plays after a restart", async () => {
  await inFolder(async (root) => {
    await atConsole(root, async (desk) => {
      const done = act(desk, { do: "page", title: "Times", html: "<p>1</p>", file: "chart" });

      await shown(desk, SHOWN);
      await done;
      await act(desk, { do: "changeFile", file: "chart", html: "<p>2</p>" });

      const about = "Shows a page and changes it";

      await desk.client.call("saveScenario", { thread: THREAD, name: "my-page", about });
    });

    assert.deepEqual(await readdir(join(root, "scenarios")), ["my-page.json"]);

    await atConsole(root, async (desk) => {
      const play = { thread: THREAD, scenario: "my-page", speed: "fast" };

      await desk.client.call("play", play);

      const path = (await shown(desk, SHOWN))?.path ?? "";

      await desk.client.idle(THREAD);
      assert.equal(await readFile(path, "utf8"), "<p>2</p>");
    });
  });
});

test("pages of a server that is gone are removed at the start", async () => {
  const left = join(BY_HAND, String(NO_PROCESS));

  await mkdir(join(left, "session"), { recursive: true });
  await writeFile(join(left, "session", "chart.html"), "");

  await inFolder((root) =>
    atConsole(root, () => {
      assert.equal(existsSync(left), false);

      return Promise.resolve();
    }),
  );
});

test("a file of a page is a name and no path", () => {
  const page = { do: "page", title: "Times", html: "" };

  assert.deepEqual(readAct({ ...page, file: "chart-2" }), { ...page, file: "chart-2" });
  assert.deepEqual(readAct(page), page);

  for (const file of ["../chart", "/tmp/chart", "a/b", "chart.html", "", "Chart", 1]) {
    assert.throws(() => readAct({ ...page, file }), /cannot do this/);
    assert.throws(() => readAct({ do: "changeFile", html: "", file }), /cannot do this/);
  }

  assert.throws(() => readAct({ do: "changeFile", html: "" }), /cannot do this/);
});
