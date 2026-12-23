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
import { endOf } from "../../../text";
import { mayOfferBypass } from "../options/modes";

type Start = {
  cli: string;
  folder: string;
  session: { sessionId: string } | { resume: string };
  input: AsyncIterable<SDKUserMessage>;
  canUseTool: CanUseTool;
  stderr: (said: string) => void;
};

type Receipt = SDKControlInterruptResponse | undefined;
type Interruptible = { interrupt(options?: { cancelQueued: boolean }): Promise<Receipt> };

const STDERR_KEPT = 16 * 1024;

export class Stderr {
  private said = "";

  readonly add = (said: string): void => {
    this.said = endOf(this.said + said, STDERR_KEPT);
  };

  text(): string {
    return this.said.trim();
  }
}

export function startQuery({ cli, folder, session, input, canUseTool, stderr }: Start): Query {
  return query({
    prompt: input,
    options: {
      ...session,
      cwd: folder,
      systemPrompt: { type: "preset", preset: "claude_code" },
      pathToClaudeCodeExecutable: cli,
      includePartialMessages: true,
      canUseTool,
      disallowedTools: ["Agent(statusline-setup)"],
      ...(mayOfferBypass ? { allowDangerouslySkipPermissions: true } : {}),
      stderr,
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
