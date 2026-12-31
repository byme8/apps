import type { Seen } from "../link/apply";
import { beforeIntent, useSeen } from "../link/store";
import type { Intent } from "../link/types";
import { focusList, focusMessage } from "../shell/places";
import { isThread, keepSpot, keyOfThread, setSpot, useCursor } from "./cursor";
import { openRunIn } from "./runs/key";
import { followEscape } from "./search/escape";
import { heedSearch } from "./search/typed";
import { followRow } from "./tree/anchor";

const MOVES: Intent["kind"][] = ["move", "moveGroup", "newGroup"];
const BETWEEN: Intent["kind"][] = ["name", "typed", "weigh", "flushed", "notes"];

let from: string | null = null;
let known: ReadonlySet<string> | null = null;

function minds(intent: Intent): void {
  const { kind } = intent;

  if (BETWEEN.includes(kind)) {
    return;
  }

  const isEmptyGroup = intent.kind === "newGroup" && intent.with === null;

  followRow(MOVES.includes(kind) && !isEmptyGroup);
  known = isEmptyGroup ? new Set(useSeen.getState().listOrder) : null;
}

function turned(now: Seen, before: Seen): void {
  if (now.finding.isSettled) {
    from = useCursor.getState().spot ?? (before.scope && keyOfThread(before.scope.thread));
    setSpot(now.listOrder[0] ?? null);
  } else {
    setSpot(from !== null && now.listItems.has(from) ? from : null);
    from = null;
  }

  if (before.isListed) {
    const isEmpty = !now.finding.isSettled && now.listOrder.length === 0;

    setTimeout(isEmpty ? focusMessage : focusList);
  }
}

function afterSearch({ finding, listOrder, listItems }: Seen): string | null {
  const first = listOrder.find(isThread) ?? null;
  const { spot } = useCursor.getState();

  if (finding.search.trim() !== "") {
    return first;
  }

  if (!finding.isSettled) {
    return null;
  }

  return spot !== null && listItems.has(spot) ? spot : first;
}

function newGroupIn({ listOrder }: Seen): string | undefined {
  return listOrder.find((key) => key.startsWith("g:") && known !== null && !known.has(key));
}

function heed(now: Seen, before: Seen): void {
  const run = openRunIn(now.scope, now.listItems);
  const opened = run ?? (now.scope && keyOfThread(now.scope.thread));
  const isSameThread = now.scope?.thread === before.scope?.thread;
  const hasSwitched = !isSameThread || now.scope?.subAgent !== before.scope?.subAgent;

  if (now.finding.isSettled !== before.finding.isSettled) {
    turned(now, before);
  } else if (hasSwitched && opened && now.listItems.has(opened)) {
    setSpot(opened);
  } else if (now.finding.search !== before.finding.search) {
    setSpot(afterSearch(now));
  } else if (now.listOrder !== before.listOrder) {
    keepSpot(now, before.listOrder);
  }

  const made = newGroupIn(now);

  if (made !== undefined) {
    known = null;
    setSpot(made);
    setTimeout(focusList);
  }

  heedSearch(now, before);
}

export function followSidebar(): void {
  useSeen.subscribe(heed);
  beforeIntent(minds);
  followEscape();
}
