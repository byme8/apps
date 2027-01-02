import { focusOn } from "@nobs/ui-kit-web/place";
import type { KeyboardEvent } from "react";

const CARD = "[data-card]";
const OPENS = "[data-opens]";

function cardsIn(column: Element | undefined): Element[] {
  return column ? [...column.querySelectorAll(CARD)] : [];
}

function firstAt(columns: Element[][], at: number): Element | undefined {
  const cards = columns.find(({ length }) => length > 0);

  return cards?.[Math.min(at, cards.length - 1)];
}

function wanted(key: string, board: Element, card: Element): Element | undefined {
  const columns = [...board.querySelectorAll("[data-column]")].map(cardsIn);
  const from = columns.findIndex((cards) => cards.includes(card));
  const cards = columns[from] ?? [];
  const at = cards.indexOf(card);

  switch (key) {
    case "ArrowDown":
      return cards[at + 1];
    case "ArrowUp":
      return cards[at - 1];
    case "ArrowRight":
      return firstAt(columns.slice(from + 1), at);
    case "ArrowLeft":
      return firstAt(columns.slice(0, from).reverse(), at);
    case "Home":
      return cards[0];
    case "End":
      return cards.at(-1);
    default:
      return undefined;
  }
}

const WALKS = ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"];

export function walk(event: KeyboardEvent<HTMLElement>): void {
  const { key, target, currentTarget, altKey, ctrlKey, metaKey, shiftKey } = event;
  const card = target instanceof Element ? target.closest(CARD) : null;

  if (!card || !WALKS.includes(key) || altKey || ctrlKey || metaKey || shiftKey) {
    return;
  }

  event.preventDefault();
  focusOn(wanted(key, currentTarget, card)?.querySelector<HTMLElement>(OPENS));
}
