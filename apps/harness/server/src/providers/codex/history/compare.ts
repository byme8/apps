import { type Compared, compared, missing } from "../../compare";
import type { Known } from "../../provider";
import type { Link } from "../link/link";
import type { PastTurn } from "../link/types";
import { isOurs } from "../session/given";
import { turnsOf } from "./turns";

const WHY_MISSING = "It may have been deleted in Codex.";
const EARLIER_CUTS = 5;

function linksOf({ id, items }: PastTurn) {
  const messages = items.filter(({ type }) => type === "userMessage");

  const links = messages.map((item) => {
    const uuid = item.clientId ?? item.id;

    return { uuid, isMessage: !isOurs(uuid) };
  });

  return [...links, { uuid: id, isMessage: false }];
}

function comparedWith(turns: PastTurn[], known: Known): Compared {
  return compared(turns.flatMap(linksOf), known, WHY_MISSING);
}

export async function comparedTurns(link: Link, known: Known): Promise<Compared | undefined> {
  const turns = await turnsOf(link, known);

  if (turns.length > 0) {
    return comparedWith(turns, known);
  }

  if (known.mark !== undefined) {
    throw missing(WHY_MISSING);
  }

  return undefined;
}

export async function cutsForFork(link: Link, known: Known): Promise<Compared[]> {
  const { mark } = known;

  if (mark === undefined) {
    return [];
  }

  const turns = await turnsOf(link, known, EARLIER_CUTS);
  const end = turns.findIndex(({ id }) => id === mark) + 1;

  if (end === 0) {
    return [comparedWith(turns, known)];
  }

  const kept = turns.slice(0, end);

  return kept
    .map(({ id }, at) => comparedWith(kept.slice(0, at + 1), { ...known, mark: id }))
    .reverse();
}
