import assert from "node:assert/strict";
import { test } from "node:test";

import { Client as McpClient } from "@modelcontextprotocol/sdk/client/index.js";
import { InMemoryTransport } from "@modelcontextprotocol/sdk/inMemory.js";
import type { Transport } from "@modelcontextprotocol/sdk/shared/transport.js";

import type { Ask } from "../../src/protocol";
import { harnessServers } from "../../src/providers/claude/tools/harness";
import { lookUpServers } from "../../src/providers/claude/tools/lookup";
import { withCodex } from "../support/codex/room";
import { answerCall, answerLookUp, rpc, useTool, wayTo, waysIn } from "../support/codex/tools";

type Listed = Record<"description" | "inputSchema" | "annotations", unknown> & { name: string };
type Server = { instance: { connect(transport: Transport): Promise<void> } };

const NAMES = {
  harness: [
    "create_group",
    "create_thread",
    "edit_group",
    "give_task",
    "list_agents",
    "list_threads",
    "organise_threads",
    "read_thread",
    "report",
    "send_message",
    "settle_thread",
    "show_page",
    "stop_thread",
  ],
  harness_conversation: ["read_conversation", "search_conversation"],
};

const NOBODY: Ask = {
  lookUp: () => Promise.reject(new Error("not asked")),
  call: () => Promise.reject(new Error("not asked")),
};

function looksOf(tools: (Partial<Listed> & { name: string })[]) {
  const looks = tools.map(({ name, description, inputSchema, annotations }) => {
    return { name, description, inputSchema, annotations };
  });

  return looks.sort((one, other) => one.name.localeCompare(other.name));
}

async function claudeHas({ instance }: Server) {
  const [near, far] = InMemoryTransport.createLinkedPair();
  const client = new McpClient({ name: "test", version: "1" });

  await instance.connect(far);
  await client.connect(near);

  const { tools } = await client.listTools();

  await client.close();

  return looksOf(tools);
}

test("Codex has the tools of Claude, with the same names, texts and inputs", async () => {
  const servers = { ...harnessServers(NOBODY), ...lookUpServers(NOBODY) };

  await withCodex(async (room) => {
    await room.open();

    for (const [server, names] of Object.entries(NAMES)) {
      const { body } = await rpc(wayTo(room, server), "tools/list");
      const tools = looksOf(body.result?.tools ?? []);

      assert.deepEqual(
        tools.map(({ name }) => name),
        names,
      );

      assert.deepEqual(tools, await claudeHas(servers[server] as unknown as Server));
    }
  });
});

test("a call reaches the app, and its answer or its failure reaches Codex", async () => {
  await withCodex(async (room) => {
    await room.open();

    const way = wayTo(room);
    const about = { thread: 7, title: "Review" };
    const sent = useTool(way, { name: "send_message", arguments: { thread: 7, text: "Hello" } });
    const what = await answerCall(room, 1, { text: "Told.", failed: false, about });

    assert.deepEqual(what, { kind: "sendMessage", thread: 7, text: "Hello" });

    assert.deepEqual((await sent).body.result, {
      content: [{ type: "text", text: "Thread 7: Review\nTold." }],
      isError: false,
    });

    const failed = useTool(way, { name: "stop_thread", arguments: { thread: 8 } });

    await answerCall(room, 1, { text: "There is no such thread.", failed: true });
    assert.equal((await failed).body.result?.isError, true);

    const found = useTool(wayTo(room, "harness_conversation"), {
      name: "search_conversation",
      arguments: {
        words: "walrus",
      },
    });

    assert.deepEqual(await answerLookUp(room, "At 3: walrus"), { kind: "search", words: "walrus" });
    assert.equal((await found).body.result?.content?.[0]?.text, "At 3: walrus");
  });
});

test("a call with a wrong input is refused before the app hears of it", async () => {
  await withCodex(async (room) => {
    await room.open();

    const { body } = await useTool(wayTo(room), {
      name: "send_message",
      arguments: { thread: "seven" },
    });

    assert.ok(body.error ?? body.result?.isError);
    await room.settled();
    assert.deepEqual(room.all("harnessCall"), []);
  });
});

test("give_task names the tasks it waits for by whole numbers", async () => {
  await withCodex(async (room) => {
    await room.open();

    const way = wayTo(room);
    const task = { prompt: "Write the notes", how: "do", folder: "nobs" };

    const give = (after: unknown) =>
      useTool(way, { name: "give_task", arguments: { ...task, after } });

    const given = give([41, 42]);

    assert.deepEqual(await answerCall(room, 1), { kind: "giveTask", ...task, after: [41, 42] });
    assert.equal((await given).body.result?.isError, false);

    for (const wrong of [41, ["41"], [-1], [1.5]]) {
      const { body } = await give(wrong);

      assert.ok(body.error ?? body.result?.isError, JSON.stringify(wrong));
    }

    await room.settled();
    assert.equal(room.all("harnessCall").length, 1);
  });
});

function callOf(server: string, tool: string, given: object) {
  return {
    type: "mcpToolCall",
    id: `${server}-${tool}`,
    server,
    tool,
    arguments: given,
    status: "completed",
    result: { content: [{ type: "text", text: "Thread 7: Review\nDone." }] },
  };
}

test("a server of the user with our name keeps it and gets nothing of ours", async () => {
  await withCodex(async (room) => {
    const { codex } = room;
    const own = { command: "their-server" };

    codex.answers["config/read"] = () => ({ config: { mcp_servers: { harness: own } } });
    await room.open();
    await room.say();

    const [started] = codex.requests("thread/start");
    const ways = waysIn(started);

    assert.deepEqual(Object.keys(ways).sort(), ["harness_2", "harness_conversation"]);
    assert.ok(!JSON.stringify(started).includes("their-server"));

    codex.item(callOf("harness", "send_message", { thread: 7, text: "x" }));
    codex.item(callOf("harness", "show_page", { title: "Theirs" }));
    codex.item(callOf("harness_2", "send_message", { thread: 7, text: "x" }));
    codex.item(callOf("harness_2", "show_page", { title: "Ours" }));
    await room.settled();

    const rows = new Map(room.all("tool").map((row) => [row.id, row]));
    const theirs = rows.get("harness-send_message");
    const ours = rows.get("harness_2-send_message");

    assert.deepEqual([...rows.keys()].sort(), [
      "harness-send_message",
      "harness-show_page",
      "harness_2-send_message",
    ]);

    assert.deepEqual([ours?.kind, ours?.thread], ["thread", 7]);
    assert.notEqual(theirs?.kind, "thread");
    assert.equal(theirs?.thread, undefined);
    assert.notEqual(theirs?.title, ours?.title);
  });
});
