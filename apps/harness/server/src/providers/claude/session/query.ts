import {
  type AccountInfo,
  type CanUseTool,
  type Query,
  type SDKUserMessage,
  query,
} from "@anthropic-ai/claude-agent-sdk";

import { mayOfferBypass } from "../options/modes";

type Start = {
  cli: string;
  folder: string;
  sessionId: string;
  input: AsyncIterable<SDKUserMessage>;
  canUseTool: CanUseTool;
  stderr: (said: string) => void;
};

export function startQuery({ cli, folder, sessionId, input, canUseTool, stderr }: Start): Query {
  return query({
    prompt: input,
    options: {
      cwd: folder,
      sessionId,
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

export function isSignedOut(account: AccountInfo): boolean {
  const { apiProvider = "firstParty", apiKeySource = "none", tokenSource } = account;

  return apiProvider === "firstParty" && tokenSource === "none" && apiKeySource === "none";
}
