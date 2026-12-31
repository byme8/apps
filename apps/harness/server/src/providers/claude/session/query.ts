import {
  type AccountInfo,
  type CanUseTool,
  type Query,
  type SDKControlInterruptResponse,
  type SDKMessage,
  type SDKUserMessage,
  query,
} from "@anthropic-ai/claude-agent-sdk";

import { logError } from "../../../log";
import { type Ask, RequestError } from "../../../protocol";
import { endOf } from "../../../text";
import type { RunSettings } from "../../../workers/types";
import type { Sink } from "../../provider";
import { mayOfferBypass } from "../options/modes";
import { toolsOf } from "../options/tools";
import { ABOUT_LIMITS, limitsFor } from "../permissions/limits";
import { beforeSymbolEdit } from "../permissions/symbol-edits";
import { announcing } from "../spawn";
import type { ToolCalls } from "../tools/calls";
import { HARNESS_TOOLS, harnessServers } from "../tools/harness";
import { ABOUT_HARNESS } from "../tools/harness-texts";
import { LOOK_UP_TOOLS, lookUpServers } from "../tools/lookup";
import { symbolEditServers } from "../tools/symbol-edit/tool";
import { ABOUT_SYMBOLS, SYMBOL_TOOLS, symbolTools } from "../tools/symbols";
import { ABOUT_WORKERS, NO_SHELL, workerTools } from "../tools/workers";
import type { Behind } from "../tools/workers/behind";
import { RUN_OUTPUT } from "../tools/workers/run-output";
import type { Beginning } from "./beginning";
import { hideExpectedWarning } from "./warnings";

type Start = {
  cli: string;
  folder: string;
  session: Beginning;
  input: AsyncIterable<SDKUserMessage>;
  canUseTool: CanUseTool;
  stderr: (said: string) => void;
  ask: Ask;
  symbols: boolean;
  calls: ToolCalls;
  runs?: RunSettings | undefined;
  behind: Behind;
  sink: Sink;
};

type Receipt = SDKControlInterruptResponse | undefined;
type Interruptible = { interrupt(options?: { cancelQueued: boolean }): Promise<Receipt> };

const STDERR_KEPT = 16 * 1024;

hideExpectedWarning();

export class Stderr {
  private said = "";

  readonly add = (said: string): void => {
    this.said = endOf(this.said + said, STDERR_KEPT);
  };

  text(): string {
    return this.said.trim();
  }
}

function allowedTools(hasSymbols: boolean, hasWorkers: boolean): string[] {
  return [
    ...LOOK_UP_TOOLS,
    ...HARNESS_TOOLS,
    ...(hasSymbols ? SYMBOL_TOOLS : []),
    ...(hasWorkers ? [RUN_OUTPUT] : []),
  ];
}

function disallowedTools(hasWorkers: boolean, takenAway: string[] = []): string[] {
  return ["Agent(statusline-setup)", ...(hasWorkers ? NO_SHELL : []), ...takenAway];
}

function toolsetOf(start: Start) {
  const { folder, ask, runs, behind, sink } = start;
  const { edits } = start.calls;
  const symbols = start.symbols ? symbolTools(ask, folder) : undefined;

  const workers =
    symbols && runs && workerTools(folder, runs, { sink, ask, behind, symbols: true });

  const symbolEdit = symbols && {
    servers: symbolEditServers(ask, edits),
    hooks: [beforeSymbolEdit({ ask, edits, folder })],
  };

  const about = symbols ? [ABOUT_SYMBOLS, ...(workers ? [ABOUT_WORKERS] : []), ABOUT_LIMITS] : [];
  const limits = symbols && limitsFor(ask, folder, about);

  const beforeTool = [
    ...(symbols?.hooks.PreToolUse ?? []),
    ...(symbolEdit?.hooks ?? []),
    ...(workers?.hooks ?? []),
    ...(limits?.hooks.PreToolUse ?? []),
  ];

  return {
    about,
    stop: () => workers?.stop(),
    options: {
      mcpServers: {
        ...lookUpServers(ask),
        ...harnessServers(ask),
        ...symbols?.servers,
        ...symbolEdit?.servers,
        ...workers?.servers,
      },
      allowedTools: allowedTools(Boolean(symbols), Boolean(workers)),
      disallowedTools: disallowedTools(Boolean(workers), limits?.takenAway),
      ...(limits ? { hooks: { ...limits.hooks, PreToolUse: beforeTool } } : {}),
    },
  };
}

export function startQuery(start: Start): Query {
  const { cli, folder, session, input, canUseTool, stderr, sink } = start;
  const toolset = toolsetOf(start);
  const tools = toolsOf(folder);
  const begin = announcing(sink, stderr);

  return query({
    prompt: input,
    options: {
      ...session,
      ...toolset.options,
      cwd: folder,
      systemPrompt: {
        type: "preset",
        preset: "claude_code",
        append: [ABOUT_HARNESS, ...toolset.about].join("\n\n"),
      },
      pathToClaudeCodeExecutable: cli,
      includePartialMessages: true,
      forwardSubagentText: true,
      extraArgs: { "replay-user-messages": null },
      canUseTool,
      ...(tools ? { tools } : {}),
      ...(mayOfferBypass ? { allowDangerouslySkipPermissions: true } : {}),
      stderr,
      spawnClaudeCodeProcess: (options) => {
        const process = begin(options);

        process.once("exit", () => {
          toolset.stop();
          start.calls.edits.clear();
        });

        return process;
      },
    },
  });
}

export async function readToEnd(
  running: Query,
  received: (message: SDKMessage) => void,
): Promise<string> {
  try {
    for await (const message of running) {
      received(message);
    }
  } catch (error) {
    if (error instanceof Error) {
      return error.message;
    }
  }

  return "The process has ended.";
}

export async function interruptQuery(
  running: Interruptible,
  cancelQueued: boolean,
): Promise<string[]> {
  try {
    const receipt = await running.interrupt(cancelQueued ? { cancelQueued } : undefined);

    return receipt?.cancelled ?? [];
  } catch (error) {
    logError("an interrupt", error);

    return [];
  }
}

export function isSignedOut(account: AccountInfo): boolean {
  const { apiProvider = "firstParty", apiKeySource = "none", tokenSource } = account;

  return apiProvider === "firstParty" && tokenSource === "none" && apiKeySource === "none";
}

export function requireAccount(account: AccountInfo): void {
  if (isSignedOut(account)) {
    throw new RequestError("signIn", "Claude Agent has no account to work with.");
  }
}
