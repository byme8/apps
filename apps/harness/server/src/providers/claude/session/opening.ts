import { getSessionMessages } from "@anthropic-ai/claude-agent-sdk";

import { RequestError } from "../../../protocol";
import { missing } from "../../compare";
import type { Known } from "../../provider";
import { WHY_MISSING, compare } from "../history/compare";
import { ClaudeSession } from "./session";
import type { Start } from "./types";
import { startedInTime } from "./waiting";

const NOT_FOUND = /No conversation found with session ID/i;

function problemOf(error: unknown, stderr: string): RequestError {
  if (error instanceof RequestError) {
    return error;
  }

  const message = error instanceof Error ? error.message : "The session did not start.";

  if (NOT_FOUND.test(message) || NOT_FOUND.test(stderr)) {
    return missing(WHY_MISSING);
  }

  return new RequestError("agent", message, stderr);
}

async function opened(
  session: ClaudeSession,
  announce: () => Promise<void> | void,
): Promise<ClaudeSession> {
  try {
    await startedInTime(session.open(), () => session.stderr());
    await announce();

    return session;
  } catch (error) {
    await session.close();

    throw problemOf(error, session.stderr());
  }
}

export function create(start: Start): Promise<ClaudeSession> {
  const session = new ClaudeSession(start);

  return opened(session, () => session.sendCommands());
}

export async function resume(start: Start, known: Known): Promise<ClaudeSession> {
  const chain = await getSessionMessages(known.session, { includeSystemMessages: true });
  const found = compare(chain, known);
  const session = new ClaudeSession(start, { session: known.session, ...found });

  return opened(session, () => session.announce());
}
