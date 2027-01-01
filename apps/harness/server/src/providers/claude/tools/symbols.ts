import type { HookCallback, HookCallbackMatcher } from "@anthropic-ai/claude-agent-sdk";

import type { Ask } from "../../../protocol";
import { SYMBOL_CARDS, type SymbolCall } from "../../../symbols";
import type { Origin } from "../../tools/shared";
import { LOOK_KINDS, SYMBOL_SERVER, pathsOf, symbolLooks } from "../../tools/symbols/look";
import { type Fields, fieldsOf, text } from "../fields";
import { nameIn, serversOf } from "./harness-tools";

const CALL_ID = "claudecode/toolUseId";

const KIND_OF: Record<string, SymbolCall["kind"]> = Object.fromEntries(
  Object.entries(LOOK_KINDS).map(([name, kind]) => [nameIn(SYMBOL_SERVER, name), kind]),
);

export const SYMBOL_TOOLS = Object.keys(KIND_OF);

export const SYMBOL_TOOL_CARDS = Object.fromEntries(
  Object.entries(KIND_OF).map(([name, kind]) => [name, SYMBOL_CARDS[kind]]),
);

export function symbolKind(name: string): SymbolCall["kind"] | undefined {
  return KIND_OF[name];
}

export function symbolPaths(name: string, input: Fields): string[] {
  return pathsOf(symbolKind(name), input);
}

export function callId(extra: unknown): string | undefined {
  return text(fieldsOf(fieldsOf(extra)._meta)[CALL_ID]);
}

export class Folders {
  private readonly noted = new Map<string, Origin>();

  readonly note: HookCallback = async (input) => {
    if (input.hook_event_name === "PreToolUse") {
      const { tool_use_id: call, cwd: folder, agent_id: agent } = input;

      this.noted.set(call, { folder, ...(agent === undefined ? {} : { agent }) });
    }

    return {};
  };

  readonly originOf = (extra: unknown): Origin => {
    const call = callId(extra);
    const noted = call === undefined ? undefined : this.noted.get(call);
    const { signal } = extra as { signal?: AbortSignal };

    if (call !== undefined) {
      this.noted.delete(call);
    }

    return { ...(call === undefined ? {} : { call }), ...noted, ...(signal ? { signal } : {}) };
  };
}

export function symbolTools(ask: Ask, session: string) {
  const folders = new Folders();
  const matcher = `${nameIn(SYMBOL_SERVER, "")}.*`;
  const beforeTool: HookCallbackMatcher = { matcher, hooks: [folders.note] };

  return {
    servers: serversOf(symbolLooks(ask, session), folders.originOf),
    hooks: { PreToolUse: [beforeTool] },
  };
}
