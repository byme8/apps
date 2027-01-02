import { focusOn } from "@nobs/ui-kit-web/place";
import type { KeyboardEvent } from "react";

const CARD = "[data-card]";
const ROW = "[data-lane-row]";
const OPENS = "[data-opens]";

type Stops = { board: Element; stop: Element };

function allIn(place: Element | null | undefined, what: string): Element[] {
  return place ? [...place.querySelectorAll(what)] : [];
}

function firstAt(columns: Element[][], at: number): Element | undefined {
  const cards = columns.find(({ length }) => length > 0);

  return cards?.[Math.min(at, cards.length - 1)];
}

function columnsAround({ board, stop }: Stops): Element[][] {
  const lane = isStack(board) ? null : stop.closest("[data-lane]");

  return allIn(lane ?? board, "[data-column]").map((column) => allIn(column, CARD));
}

function isStack(board: Element): boolean {
  return board instanceof HTMLElement && board.dataset.flow === "stack";
}

function beside(stops: Element[], stop: Element | null | undefined, by: number) {
  return stop ? stops[stops.indexOf(stop) + by] : undefined;
}

function rowOf(stop: Element): Element | null | undefined {
  return stop.closest("[data-lane]")?.querySelector(ROW);
}

function ofCard(key: string, at: Stops): Element | undefined {
  const { board, stop } = at;
  const columns = columnsAround(at);
  const from = columns.findIndex((cards) => cards.includes(stop));
  const cards = columns[from] ?? [];
  const place = cards.indexOf(stop);

  switch (key) {
    case "ArrowDown":
      return cards[place + 1] ?? beside(allIn(board, ROW), rowOf(stop), 1);
    case "ArrowUp":
      return cards[place - 1] ?? rowOf(stop) ?? undefined;
    case "ArrowRight":
      return firstAt(columns.slice(from + 1), place);
    case "ArrowLeft":
      return firstAt(columns.slice(0, from).reverse(), place);
    case "Home":
      return cards[0];
    case "End":
      return cards.at(-1);
    default:
      return undefined;
  }
}

function ofRow(key: string, { board, stop }: Stops): Element | undefined {
  const rows = allIn(board, ROW);

  switch (key) {
    case "ArrowDown":
      return allIn(stop.closest("[data-lane]"), CARD)[0] ?? beside(rows, stop, 1);
    case "ArrowUp":
      return beside(rows, stop, -1);
    case "Home":
      return rows[0];
    case "End":
      return rows.at(-1);
    default:
      return undefined;
  }
}

function wanted(key: string, at: Stops): Element | undefined {
  const step = { ArrowDown: 1, ArrowUp: -1 }[key];

  if (step !== undefined && isStack(at.board)) {
    return beside(allIn(at.board, `${CARD}, ${ROW}`), at.stop, step);
  }

  return at.stop.matches(ROW) ? ofRow(key, at) : ofCard(key, at);
}

const WALKS = ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"];

export function walk(event: KeyboardEvent<HTMLElement>): void {
  const { key, target, currentTarget, altKey, ctrlKey, metaKey, shiftKey } = event;
  const stop = target instanceof Element ? target.closest(`${CARD}, ${ROW}`) : null;
  const isTaken = event.defaultPrevented || altKey || ctrlKey || metaKey || shiftKey;

  if (!stop || !WALKS.includes(key) || isTaken) {
    return;
  }

  event.preventDefault();

  const next = wanted(key, { board: currentTarget, stop });

  focusOn(next?.matches(ROW) ? (next as HTMLElement) : next?.querySelector<HTMLElement>(OPENS));
}
