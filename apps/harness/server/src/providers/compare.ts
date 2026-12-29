import { RequestError } from "../protocol";
import type { Known } from "./provider";

const ELSEWHERE = "The conversation was continued outside Harness.";

export type Link = { uuid: string; isMessage: boolean };
export type Compared = { mark: string; read: string[] };

export function missing(why: string): RequestError {
  return new RequestError("sessionGone", `The agent's copy of the conversation is missing. ${why}`);
}

export function compared(chain: Link[], { mark, sent }: Known, whyMissing: string): Compared {
  const last = chain.at(-1);

  if (!last) {
    throw missing(whyMissing);
  }

  const ours = new Set(sent);
  const at = mark === undefined ? -1 : chain.findIndex(({ uuid }) => uuid === mark);
  const isRewritten = mark !== undefined && at < 0;
  const after = chain.slice(at + 1);
  const isForeign = after.some(({ uuid, isMessage }) => isMessage && !ours.has(uuid));

  if (isRewritten || isForeign) {
    throw new RequestError("sessionGone", ELSEWHERE);
  }

  return { mark: last.uuid, read: chain.map(({ uuid }) => uuid).filter((uuid) => ours.has(uuid)) };
}

export function forked(chain: Link[], known: Known, whyMissing: string): Compared {
  const ours = new Set(known.sent);
  const at = chain.findIndex(({ uuid }) => uuid === known.mark);

  const later = chain.findIndex(({ uuid, isMessage }, place) => {
    return place > at && isMessage && !ours.has(uuid);
  });

  return compared(later < 0 ? chain : chain.slice(0, later), known, whyMissing);
}
