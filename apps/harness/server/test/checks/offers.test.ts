import assert from "node:assert/strict";
import { test } from "node:test";

import { OfferChecks } from "../../src/checks/offers";
import type { SessionOption } from "../../src/protocol";
import type { Provider } from "../../src/providers/provider";
import { withCodex } from "../support/codex/room";
import { withTimers } from "../support/timers";

const LONGEST_MS = 25_000;
const MODELS: SessionOption[] = [];

type Asked = { signal: AbortSignal; answer: (options: SessionOption[]) => void };
type Offer = { options: SessionOption[] };

function agent(id: string) {
  const asked: Asked[] = [];

  const offer = (signal: AbortSignal): Promise<SessionOption[]> => {
    return new Promise((answer, reject) => {
      asked.push({ signal, answer });
      signal.addEventListener("abort", () => reject(signal.reason), { once: true });
    });
  };

  return { asked, provider: { definition: { id }, offer } as unknown as Provider };
}

test("an agent is read once at a time, and each agent on its own", async () => {
  const { asked, provider } = agent("one");
  const other = agent("two");
  const checks = new OfferChecks([provider, other.provider]);
  const both = [checks.check("one"), checks.check("one")];

  const second = checks.check("two");

  assert.deepEqual([asked.length, other.asked.length], [1, 1]);
  asked[0]?.answer(MODELS);
  assert.deepEqual(await Promise.all(both), [{ options: MODELS }, { options: MODELS }]);

  const next = checks.check("one");

  assert.equal(asked.length, 2);
  asked[1]?.answer(MODELS);
  other.asked[0]?.answer(MODELS);
  await Promise.all([next, second]);
});

test("a reading that hangs is ended after 25 seconds, and the next one starts anew", async () => {
  await withTimers(async (due) => {
    const { asked, provider } = agent("one");
    const checks = new OfferChecks([provider]);
    const check = checks.check("one");

    due(LONGEST_MS);
    await assert.rejects(check, { code: "timeOut" });
    assert.equal(asked[0]?.signal.aborted, true);

    void checks.check("one");
    assert.equal(asked.length, 2);
  });
});

test("a server that stops ends its readings and tells nobody that they failed", async () => {
  const { asked, provider } = agent("one");
  const checks = new OfferChecks([provider]);
  let hasAnswer = false;

  const told = () => {
    hasAnswer = true;
  };

  void checks.check("one").then(told, told);
  await checks.stopAll();
  await new Promise((resolve) => setImmediate(resolve));

  assert.equal(asked[0]?.signal.aborted, true);
  assert.equal(hasAnswer, false);
});

test("the models of Codex are read without a thread, and its process ends", async () => {
  await withCodex(async ({ client, codex, folder }) => {
    const { options } = (await client.call("offer", { harness: "codex" })) as Offer;
    const model = options.find(({ id }) => id === "model");
    const values = model && "groups" in model ? model.groups.flatMap((group) => group.values) : [];

    assert.deepEqual(
      values.map(({ value }) => value),
      ["large", "small"],
    );

    await codex.until("the end of the process", () => codex.running === 0 || undefined);
    assert.equal(codex.pids.length, 1);
    assert.deepEqual(codex.requests("thread/start"), []);
    assert.ok(!JSON.stringify(codex.heard).includes(folder));
  });
});

test("Codex that cannot tell its models fails the reading, and its process ends", async () => {
  await withCodex(async ({ client, codex }) => {
    codex.answers["model/list"] = () => {
      throw new Error("not now");
    };

    await assert.rejects(client.call("offer", { harness: "codex" }));
    await codex.until("the end of the process", () => codex.running === 0 || undefined);
  });
});
