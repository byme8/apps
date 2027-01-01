import { tmpdir } from "node:os";

import { type Query, type SDKUserMessage, query } from "@anthropic-ai/claude-agent-sdk";

const silent: AsyncIterable<SDKUserMessage> = {
  [Symbol.asyncIterator]: () => ({ next: () => new Promise(() => undefined) }),
};

function startQuery(cli: string, abortController: AbortController): Query {
  return query({
    prompt: silent,
    options: {
      pathToClaudeCodeExecutable: cli,
      abortController,
      persistSession: false,
      settingSources: ["user"],
      settings: { disableAllHooks: true },
      settingsDelivery: "initialize",
      mcpServers: {},
      strictMcpConfig: true,
      tools: [],
      cwd: tmpdir(),
    },
  });
}

export async function askSilently<T>(
  cli: string,
  signal: AbortSignal,
  read: (running: Query) => Promise<T>,
): Promise<T> {
  signal.throwIfAborted();

  const abortController = new AbortController();
  const running = startQuery(cli, abortController);

  const stop = (): void => {
    abortController.abort();
    running.close();
  };

  signal.addEventListener("abort", stop, { once: true });

  try {
    return await read(running);
  } finally {
    signal.removeEventListener("abort", stop);
    stop();
  }
}
