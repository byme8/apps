import { logError } from "../../../log";
import type { ToolPatch } from "../../../protocol";
import type { Link } from "../link/link";
import { anything } from "../link/types";
import { type Ask, NO, YES } from "./choices";

export type Said = "yes" | "no" | "stopped";
export type OwnAsk = Ask & { send: (reply: object) => void };

type Held = { link: Link; thread: string };

const HOLD = "thread/increment_elicitation";
const LET_GO = "thread/decrement_elicitation";

async function tell({ link, thread }: Held, method: string): Promise<boolean> {
  try {
    await link.request(method, { threadId: thread }, anything);

    return true;
  } catch (error) {
    logError(`codex: ${method}`, error);

    return false;
  }
}

function hold(held: Held): () => void {
  const isHeld = tell(held, HOLD);
  let isOver = false;

  return () => {
    if (isOver) {
      return;
    }

    isOver = true;
    void isHeld.then((known) => known && tell(held, LET_GO));
  };
}

export function ownAsk(tool: ToolPatch, held: Held, said: (said: Said) => void): OwnAsk {
  const letGo = hold(held);

  return {
    tool,
    offers: [
      { ...YES, reply: { said: "yes" } },
      { ...NO, reply: { said: "no" } },
    ],
    stop: { said: "stopped" },
    send: (reply) => {
      letGo();
      said((reply as { said: Said }).said);
    },
  };
}
