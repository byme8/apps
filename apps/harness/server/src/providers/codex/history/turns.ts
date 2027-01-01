import { RequestError } from "../../../protocol";
import type { Known } from "../../provider";
import type { Link } from "../link/link";
import { type PastTurn, turnPage } from "../link/types";

const NOT_THERE = /^(?:no rollout found for thread id|thread not loaded:)/;
const PAGE = { limit: 20, sortDirection: "desc", itemsView: "full" };

async function newestTurns(
  link: Link,
  { session, mark }: Known,
  before: number,
): Promise<PastTurn[]> {
  const turns: PastTurn[] = [];
  let cursor: string | null | undefined;

  do {
    const params = { threadId: session, cursor, ...PAGE };
    const page = await link.request("thread/turns/list", params, turnPage);

    turns.push(...page.data);

    const at = turns.findIndex(({ id }) => id === mark);

    cursor = at >= 0 && turns.length > at + before ? undefined : page.nextCursor;
  } while (cursor);

  return turns.reverse();
}

export async function turnsOf(link: Link, known: Known, before = 0): Promise<PastTurn[]> {
  try {
    return await newestTurns(link, known, before);
  } catch (error) {
    if (error instanceof RequestError && NOT_THERE.test(error.message)) {
      return [];
    }

    throw error;
  }
}
