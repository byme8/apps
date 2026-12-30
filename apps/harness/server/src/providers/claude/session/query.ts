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
import type { Sink } from "../../provider";
import { mayOfferBypass } from "../options/modes";
import { toolsOf } from "../options/tools";
import { announcing } from "../spawn";
import { HARNESS_TOOLS, harnessServers } from "../tools/harness";
import { ABOUT_HARNESS } from "../tools/harness-texts";
import { LOOK_UP_TOOLS, lookUpServers } from "../tools/lookup";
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

export function startQuery(start: Start): Query {
  const { cli, folder, session, input, canUseTool, stderr, ask, sink } = start;
  const tools = toolsOf(folder);

  return query({
    prompt: input,
    options: {
      ...session,
      mcpServers: { ...lookUpServers(ask), ...harnessServers(ask) },
      allowedTools: [...LOOK_UP_TOOLS, ...HARNESS_TOOLS],
      cwd: folder,
      systemPrompt: { type: "preset", preset: "claude_code", append: ABOUT_HARNESS },
      pathToClaudeCodeExecutable: cli,
      includePartialMessages: true,
      forwardSubagentText: true,
      extraArgs: { "replay-user-messages": null },
      canUseTool,
      disallowedTools: ["Agent(statusline-setup)"],
      ...(tools ? { tools } : {}),
      ...(mayOfferBypass ? { allowDangerouslySkipPermissions: true } : {}),
      stderr,
      spawnClaudeCodeProcess: announcing(sink, stderr),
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
