import assert from "node:assert/strict";
import { test } from "node:test";

import { CODEX_THREAD, opened } from "../../support/codex/answers";
import { THREAD, withCodex } from "../../support/codex/room";
import { givenTo, listsHooks, opensWithSymbols, withSymbols } from "../../support/codex/symbols";

const SHELL = "features.shell_tool";
const OWN = ["harness", "harness_conversation"];
const SYMBOLS = ["harness_edit", "harness_guard", "harness_symbols", "harness_workers"];
const TOLD = /apply_patch refuses them/;

const TURN = { id: "turn-1", items: [{ type: "userMessage", id: "item-1", clientId: "first" }] };
const KNOWN = { session: CODEX_THREAD, mark: "turn-1", sent: ["first"] };

test("the switch takes the shell away and gives the hook for this session only", async () => {
  await withSymbols(async (room) => {
    await opensWithSymbols(room);

    const { config, developerInstructions } = givenTo(room);
    const { state = {}, PreToolUse: groups = [] } = config.hooks ?? {};
    const servers = Object.keys(config.mcp_servers as object).sort();

    assert.equal(config[SHELL], false);
    assert.deepEqual(servers, [...OWN, ...SYMBOLS].sort());
    assert.match(developerInstructions, TOLD);
    assert.ok(groups.some(({ matcher }) => new RegExp(matcher).test("apply_patch")));
    assert.ok(groups.some(({ matcher }) => new RegExp(matcher).test("mcp__node_repl__js")));
    assert.ok(groups.every(({ matcher }) => !new RegExp(matcher).test("mcp__notes__write")));
    assert.equal(Object.keys(state).length, groups.length);
    assert.ok(Object.keys(state).every((key) => key.startsWith("/<session-flags>/")));

    const written = room.codex.heard.filter(({ method }) =>
      /^config\/.*write/iu.test(method ?? ""),
    );

    assert.deepEqual(written, []);

    await room.say();

    const [turn] = room.codex.requests("turn/start");

    assert.ok(turn && !("additionalContext" in turn));
  });
});

test("the session does not start when Codex does not run our hook", async () => {
  await withSymbols(async (room) => {
    const isPatch = (hook: object) => JSON.stringify(hook).includes("pre_tool_use:0:0");

    const faults: Record<string, (hook: object) => object[]> = {
      "is missing": (hook) => (isPatch(hook) ? [] : [hook]),
      "is switched off": (hook) => [{ ...hook, enabled: false }],
      "is not trusted": (hook) => [{ ...hook, trustStatus: "untrusted" }],
      "is another one": (hook) => [{ ...hook, currentHash: "sha256:other" }],
      "is the user's": (hook) => [{ ...hook, source: "user" }],
    };

    for (const [at, [fault, change]] of Object.entries(faults).entries()) {
      room.codex.answers["hooks/list"] = listsHooks(room, change);

      const opening = room.open(THREAD + at, { symbols: true });

      await assert.rejects(opening, { code: "agent", message: /does not run the check/ }, fault);
    }

    room.codex.answers["thread/turns/list"] = () => ({ data: [TURN] });

    await assert.rejects(room.resume({ ...KNOWN, symbols: true }), /does not run the check/);
  });
});

test("a conversation that goes on and a fork hear of the switch with each message", async () => {
  for (const fork of [false, true]) {
    await withSymbols(async (room) => {
      room.codex.answers["thread/turns/list"] = () => ({ data: [TURN] });
      room.codex.answers["thread/fork"] = () => opened();
      await room.resume({ ...KNOWN, symbols: true, fork });
      assert.equal(givenTo(room).config[SHELL], false);

      for (const at of [0, 1]) {
        await room.say();

        const { additionalContext } = await room.codex.request("turn/start", at);
        const told = additionalContext as { harness_symbol_tools?: Record<string, string> };

        assert.match(told.harness_symbol_tools?.value ?? "", TOLD);
        assert.equal(told.harness_symbol_tools?.kind, "application");
        room.codex.endTurn();
        await room.next("turnEnded");
      }
    });
  }
});

test("with the switch off there is no hook and no symbol tool, and the shell stays", async () => {
  await withCodex(async (room) => {
    room.codex.answers["thread/turns/list"] = () => ({ data: [TURN] });

    for (const open of [() => room.open(), () => room.resume(KNOWN)]) {
      await open();

      const { config, developerInstructions } = givenTo(room);

      assert.deepEqual(Object.keys(config.mcp_servers as object).sort(), OWN);
      assert.ok(!(SHELL in config) && !("hooks" in config));
      assert.doesNotMatch(developerInstructions, TOLD);
    }

    await room.say();
    assert.deepEqual(room.codex.requests("turn/start")[0]?.additionalContext, {});
    assert.deepEqual(room.codex.requests("hooks/list"), []);
  });
});
