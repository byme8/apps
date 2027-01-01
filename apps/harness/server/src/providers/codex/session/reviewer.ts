import { logError } from "../../../log";
import type { Link } from "../link/link";
import { settingsApplied } from "../link/types";
import { reviewerNow } from "../options/modes";
import type { Turn } from "./turn";

type Running = { link: Link; thread: string; turn: Turn; wanted: () => string };

async function change({ link, thread: threadId, turn, wanted }: Running): Promise<void> {
  const mode = wanted();
  const approvalsReviewer = turn.mode && reviewerNow(turn.mode, mode);

  if (!approvalsReviewer || turn.mode === mode) {
    return;
  }

  const turnId = await turn.named;

  if (turnId === undefined) {
    return;
  }

  try {
    const params = { threadId, turnId, approvalsReviewer };

    await link.request("turn/settings/update", params, settingsApplied);
    turn.mode = mode;
  } catch (error) {
    logError("codex: a mode picked during a turn", error);
  }
}

export function changeReviewer(running: Running): Promise<void> {
  const { turn } = running;

  turn.changing = turn.changing.then(() => change(running));

  return turn.changing;
}
