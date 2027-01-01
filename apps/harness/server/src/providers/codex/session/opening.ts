import { RequestError } from "../../../protocol";
import type { Known } from "../../provider";
import { startedInTime } from "../../waiting";
import type { Start } from "../start";
import { OpenElsewhere } from "./elsewhere";
import { CodexSession } from "./session";

async function opened(start: Start, known?: Known, isFork = false): Promise<CodexSession> {
  const session = new CodexSession(start);
  const detail = () => session.stderr();

  try {
    await startedInTime(session.open(known, isFork), { agent: "Codex", detail });

    return session;
  } catch (error) {
    await session.close();

    const isPlain = error instanceof RequestError && error.code !== "agent";

    if (isPlain || error instanceof OpenElsewhere) {
      throw error;
    }

    const message = error instanceof Error ? error.message : "The session did not start.";

    throw new RequestError("agent", message, detail());
  }
}

export function create(start: Start): Promise<CodexSession> {
  return opened(start);
}

export function resume(start: Start, known: Known): Promise<CodexSession> {
  return opened(start, known);
}

export function fork(start: Start, known: Known): Promise<CodexSession> {
  return opened(start, known, true);
}
