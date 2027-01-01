import assert from "node:assert/strict";
import { test } from "node:test";

import type { SubAgent } from "../../../src/protocol";
import { inBackground, wake, wakesAfterAWhile } from "../../support/codex/background";
import { PlayedChild, startChild } from "../../support/codex/children";
import { type CodexRoom, withCodex } from "../../support/codex/room";

const COMMAND = "item/commandExecution/requestApproval";
const LS = { type: "commandExecution", id: "ls", command: "ls", cwd: "/", status: "inProgress" };

function listed(room: CodexRoom): SubAgent[] {
  return room.all("subAgents").at(-1)?.list ?? [];
}

function states(room: CodexRoom): Record<string, string> {
  return Object.fromEntries(listed(room).map(({ name, state }) => [name, state]));
}

test("a sub-agent is listed with its steps, its time and its end", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.say();

    const child = startChild(room, "c1", "reader");

    child.item(LS, false);
    await room.settled();
    assert.deepEqual([listed(room)[0]?.state, listed(room)[0]?.doing], ["working", "ls"]);

    child.item({ ...LS, status: "completed", exitCode: 0 });
    child.item({ type: "agentMessage", id: "said", text: "It is short." });
    child.ends();
    await room.settled();

    const [agent, ...more] = listed(room);

    assert.deepEqual([agent?.id, agent?.name, agent?.state], ["c1", "reader", "done"]);
    assert.ok(agent?.ended !== undefined && agent.ended >= agent.started);
    assert.deepEqual(more, []);

    const steps = room.all("subAgentStep").map(({ id, step }) => `${id} ${step.event}`);

    assert.ok(steps.includes("c1 tool") && steps.includes("c1 text"));
    assert.deepEqual(room.all("text"), []);
    assert.ok(!room.all("tool").some(({ id }) => id === "ls"));
  });
});

test("what a sub-agent did before it was named is listed too", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.say();

    const child = new PlayedChild(room, "c1", "early");

    child.begins();
    child.item({ type: "agentMessage", id: "said", text: "Done at once." });
    child.ends();
    child.spawned();
    await room.settled();

    assert.deepEqual(states(room), { early: "done" });
    assert.ok(room.all("subAgentStep").some(({ step }) => step.event === "text"));
  });
});

test("a card of a sub-agent names it, and the answer goes back to it", async () => {
  await withCodex(async (room) => {
    await room.open();
    await room.say();
    startChild(room, "c1", "writer");

    const { reply } = room.codex.ask(COMMAND, { threadId: "c1", itemId: "rm", command: "rm x" });
    const { request, tool } = await room.next("permission");

    assert.ok(JSON.stringify(tool.content).includes("Asked by the sub-agent writer."));

    await room.call("answer", { request, choice: "allow" });
    assert.deepEqual((await reply).result, { decision: "accept" });
  });
});

function endsWhenStopped({ codex }: CodexRoom, children: PlayedChild[]): void {
  codex.answers["turn/interrupt"] = ({ threadId }) => {
    const child = children.find(({ id }) => id === threadId);

    if (child) {
      child.ends("interrupted");
    } else {
      children.at(-1)?.begins();
      codex.endTurn("interrupted");
    }

    return {};
  };
}

test("Stop ends every sub-agent, also a nested one and one that starts meanwhile", async () => {
  await inBackground(async (room) => {
    const { codex } = room;

    await room.open();
    await room.say();

    const outer = startChild(room, "c1", "outer");
    const inner = startChild(outer, "c2", "inner");
    const late = new PlayedChild(room, "c3", "late");

    late.spawned();
    await room.settled();
    assert.deepEqual(states(room), { outer: "working", inner: "working", late: "working" });

    endsWhenStopped(room, [outer, inner, late]);

    await room.call("interrupt");
    await codex.request("turn/interrupt", 3);
    await room.settled();

    const stopped = codex.requests("turn/interrupt");

    assert.deepEqual(stopped.map(({ threadId, turnId }) => `${threadId} ${turnId}`).sort(), [
      "c1 turn-of-c1",
      "c2 turn-of-c2",
      "c3 turn-of-c3",
      "codex-thread turn-1",
    ]);

    assert.deepEqual(states(room), { outer: "stopped", inner: "stopped", late: "stopped" });
    assert.deepEqual(await wakesAfterAWhile(room), []);
  });
});

test("a sub-agent that ends after the turn wakes Codex with its last message", async () => {
  await inBackground(async (room) => {
    await room.open();
    await room.say();

    const child = startChild(room, "c1", "reader");

    room.codex.endTurn();
    await room.next("turnEnded");
    child.item({ type: "agentMessage", id: "said", text: "Three faults." });
    child.ends();

    const { name, run, report } = await wake(room);

    assert.deepEqual([name, run], ["reader", undefined]);
    assert.ok(report.includes("The sub-agent reader has finished."));
    assert.ok(report.includes("Three faults."));
  });
});
