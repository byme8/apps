import { randomUUID } from "node:crypto";

import { type SessionMessage, getSessionMessages } from "@anthropic-ai/claude-agent-sdk";

import { RequestError } from "../../../protocol";
import { missing } from "../../compare";
import type { Known } from "../../provider";
import { startedInTime } from "../../waiting";
import { WHY_MISSING, compare, compareForFork } from "../history/compare";
import { summariesIn } from "../history/summary";
import { ClaudeSession } from "./session";
import type { Resumed, Start } from "./types";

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
    await startedInTime(session.open(), {
      agent: "Claude Agent",
      detail: () => session.stderr(),
    });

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

function chainOf({ session }: Known): Promise<SessionMessage[]> {
  return getSessionMessages(session, { includeSystemMessages: true });
}

function goOn(start: Start, resumed: Resumed): Promise<ClaudeSession> {
  const session = new ClaudeSession(start, resumed);

  return opened(session, () => session.announce(resumed.summaries));
}

export async function resume(start: Start, known: Known): Promise<ClaudeSession> {
  const chain = await chainOf(known);
  const found = compare(chain, known);

  return goOn(start, { session: known.session, ...found, summaries: summariesIn(chain) });
}

export async function fork(start: Start, known: Known): Promise<ClaudeSession> {
  const chain = await chainOf(known);
  const found = compareForFork(chain, known);
  const origin = { session: known.session, cutAt: found.mark };
  const summaries = summariesIn(chain);

  return goOn(start, { session: randomUUID(), ...found, origin, summaries });
}
