import assert from "node:assert/strict";
import { join } from "node:path";

import type { Answer } from "./answers";
import { PlayedApp } from "./app";
import { type CodexRoom, THREAD, withCodex } from "./room";
import { type Posted, type Way, useTool, waysIn } from "./tools";

export const HOLD = "thread/increment_elicitation";
export const LET_GO = "thread/decrement_elicitation";
export const CODEX = "codex-thread";

const RUN_WAIT_MS = 150;
const OPENINGS = ["thread/start", "thread/resume", "thread/fork"];

type Hooks = { state: Record<string, { trusted_hash: string }>; PreToolUse: { matcher: string }[] };
type Given = { config: { hooks?: Hooks } & Record<string, unknown>; developerInstructions: string };
type Use = { agent?: string; folder?: string; call?: string; signal?: AbortSignal };

export type SymbolRoom = CodexRoom & { app: PlayedApp };

export function givenTo({ codex }: CodexRoom): Given {
  const last = codex.heard.findLast(({ method = "", params }) => {
    return OPENINGS.includes(method) && !params?.ephemeral;
  });

  return last?.params as Given;
}

export function hooksOf(room: CodexRoom): object[] {
  const { state = {} } = givenTo(room).config.hooks ?? {};

  return Object.entries(state).map(([key, { trusted_hash: currentHash }]) => {
    return { key, currentHash, source: "sessionFlags", trustStatus: "trusted", enabled: true };
  });
}

export function listsHooks(room: CodexRoom, change = (hook: object): object[] => [hook]): Answer {
  return () => ({ data: [{ hooks: hooksOf(room).flatMap(change) }] });
}

export function prepared(room: CodexRoom): SymbolRoom {
  const { answers } = room.codex;

  answers["hooks/list"] = listsHooks(room);
  answers[HOLD] = () => ({});
  answers[LET_GO] = () => ({});
  answers["thread/backgroundTerminals/list"] = () => ({ data: [] });

  return Object.assign(room, { app: new PlayedApp(room.client) });
}

export async function withSymbols(body: (room: SymbolRoom) => Promise<void>): Promise<void> {
  const args = (root: string) => ["--runs", join(root, "runs"), "--run-wait", String(RUN_WAIT_MS)];

  await withCodex((room) => body(prepared(room)), { args, hurried: true });
}

export async function opensWithSymbols(room: SymbolRoom, mode?: string): Promise<void> {
  await room.open(THREAD, { symbols: true });

  if (mode !== undefined) {
    await room.set("mode", mode);
  }
}

let calls = 0;

export function callTool(
  room: SymbolRoom,
  [server, name, given]: readonly [string, string, object],
  { agent = CODEX, folder = room.folder, call, signal }: Use = {},
): Promise<Posted> {
  calls += 1;

  const way: Way | undefined = waysIn(givenTo(room))[server];

  assert.ok(way, `Codex was not given the server ${server}.`);

  const _meta = {
    callId: call ?? `call-${calls}`,
    threadId: agent,
    "codex/sandbox-state-meta": { sandboxCwd: folder },
  };

  return useTool(way, { name, arguments: given, _meta }, signal);
}

export function edits(room: SymbolRoom, use?: Use): Promise<Posted> {
  const change = { kind: "delete", address: "src/link.rs#a@1a2b" };

  return callTool(room, ["harness_edit", "edit", { changes: [change] }], use);
}

export function runs(room: SymbolRoom, script: string, use?: Use): Promise<Posted> {
  return callTool(room, ["harness_workers", "run_worker", { name: "Build", script }], use);
}

export function textOf({ body }: Posted): string {
  return body.result?.content?.map(({ text }) => text).join("\n") ?? "";
}
