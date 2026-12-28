import { tmpdir } from "node:os";

import {
  type Options,
  type Query,
  type SDKAssistantMessageError,
  type SDKMessage,
  type SDKResultMessage,
  query,
} from "@anthropic-ai/claude-agent-sdk";

import { log } from "../../log";
import { type ErrorCode, RequestError } from "../../protocol";
import type { Question, Small } from "../provider";
import { Stderr } from "./session/query";
import { SIGN_IN } from "./session/turn";

const MODEL = "haiku";
const ROOM = 240_000;
const REFUSED = "The small model refused the request.";
const NO_RESULT = "The small model ended without an answer.";

type Seen = {
  error?: SDKAssistantMessageError | undefined;
  isRefused: boolean;
  isLimited: boolean;
};

function notice(seen: Seen, message: SDKMessage): void {
  if (message.type === "assistant") {
    seen.error = message.error ?? seen.error;
    seen.isRefused ||= message.message.stop_reason === "refusal";
  }

  if (message.type === "system" && message.subtype === "model_refusal_no_fallback") {
    seen.isRefused = true;
  }

  if (message.type === "rate_limit_event") {
    seen.isLimited ||= message.rate_limit_info.status === "rejected";
  }
}

function codeOf(seen: Seen, status: number | null | undefined, said: string): ErrorCode {
  const isLimit = seen.error === "rate_limit" || seen.error === "billing_error" || status === 429;

  if (seen.isLimited || isLimit) {
    return "limit";
  }

  const isSignIn = seen.error === "authentication_failed" || seen.error === "oauth_org_not_allowed";

  return isSignIn || status === 401 || SIGN_IN.test(said) ? "signIn" : "agent";
}

function answerOf(result: SDKResultMessage, seen: Seen, stderr: string): unknown {
  const said = result.subtype === "success" ? result.result : result.errors.join("\n");

  if (seen.isRefused || result.stop_reason === "refusal") {
    throw new RequestError("refused", said || REFUSED);
  }

  if (result.subtype === "error_max_structured_output_retries") {
    return null;
  }

  if (result.subtype === "success" && !result.is_error) {
    return result.structured_output ?? null;
  }

  const status = result.subtype === "success" ? result.api_error_status : undefined;
  const message = said || result.subtype.replaceAll("_", " ");

  throw new RequestError(codeOf(seen, status, said), message, stderr);
}

function measured({ duration_ms, modelUsage }: SDKResultMessage): void {
  const used = Object.values(modelUsage);

  const read = used.reduce(
    (sum, usage) =>
      sum + usage.inputTokens + usage.cacheReadInputTokens + usage.cacheCreationInputTokens,
    0,
  );

  const written = used.reduce((sum, usage) => sum + usage.outputTokens, 0);

  log(`small model: ${duration_ms} ms, ${read} tokens in, ${written} out`);
}

function optionsOf({ instructions, form }: Question): Options {
  return {
    model: MODEL,
    systemPrompt: instructions,
    verbatimPrompts: true,
    tools: [],
    settingSources: [],
    mcpServers: {},
    strictMcpConfig: true,
    persistSession: false,
    permissionMode: "dontAsk",
    thinking: { type: "disabled" },
    outputFormat: { type: "json_schema", schema: form as Record<string, unknown> },
    cwd: tmpdir(),
  };
}

async function answerFrom(running: Query, seen: Seen, complaints: Stderr): Promise<unknown> {
  for await (const message of running) {
    notice(seen, message);

    if (message.type === "result") {
      measured(message);

      return answerOf(message, seen, complaints.text());
    }
  }

  throw new Error(NO_RESULT);
}

function problemOf(error: unknown, seen: Seen, complaints: Stderr): RequestError {
  if (error instanceof RequestError) {
    return error;
  }

  const message = error instanceof Error ? error.message : NO_RESULT;

  return new RequestError(codeOf(seen, undefined, message), message, complaints.text());
}

async function ask(cli: string, question: Question): Promise<unknown> {
  const { text, signal } = question;
  const abortController = new AbortController();
  const complaints = new Stderr();
  const seen: Seen = { isRefused: false, isLimited: false };
  const program = { pathToClaudeCodeExecutable: cli, abortController, stderr: complaints.add };

  signal.throwIfAborted();

  const running = query({ prompt: text, options: { ...optionsOf(question), ...program } });

  const stop = () => {
    abortController.abort();
    running.close();
  };

  signal.addEventListener("abort", stop, { once: true });

  try {
    return await answerFrom(running, seen, complaints);
  } catch (error) {
    signal.throwIfAborted();

    throw problemOf(error, seen, complaints);
  } finally {
    signal.removeEventListener("abort", stop);
    running.close();
  }
}

export function claudeSmall(cli: () => Promise<string>): Small {
  return { room: ROOM, answer: async (question) => ask(await cli(), question) };
}
