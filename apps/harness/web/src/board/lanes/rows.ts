import type { BoardCard, BoardColumn, BoardLane, BoardStep } from "../../link/types";
import { STACK } from "../words";

export type Part = BoardColumn | "all";
export type Row = { board: string; part: Part };

type Around = {
  row: Row | null;
  card: BoardCard | undefined;
  cards: BoardCard[];
  lanes: BoardLane[];
  isStack: boolean;
};

export function keyOfRow({ board, part }: Row): string {
  return `${part}|${board}`;
}

function partIn(board: string, wanted: Part, cards: BoardCard[]): Part | undefined {
  const own = cards.filter((card) => card.board === board);
  const parts = STACK.map(({ column }) => column);

  return [wanted, ...parts].find((part) => own.some(({ column }) => column === part));
}

export function rowOf({ row, card, cards, lanes, isStack }: Around): Row | null {
  const isShown = lanes.some(({ board }) => board === row?.board);

  if (row && isShown) {
    const part = isStack ? partIn(row.board, row.part, cards) : "all";

    return part === undefined ? null : { board: row.board, part };
  }

  const lane = lanes.find(({ board }) => board === card?.board);

  return card && lane?.isFolded ? { board: lane.board, part: isStack ? card.column : "all" } : null;
}

export function stepOf(board: string, isUp: boolean, shown?: string[]): BoardStep | null {
  if (shown === undefined) {
    return { kind: isUp ? "up" : "down" };
  }

  const target = shown[shown.indexOf(board) + (isUp ? -1 : 1)];

  return target === undefined ? null : { kind: "at", board: target };
}

const WORDS: { column: BoardColumn; word: string }[] = [
  { column: "needsYou", word: "need you" },
  { column: "ready", word: "ready" },
  { column: "working", word: "working" },
  { column: "parked", word: "parked" },
  { column: "done", word: "done" },
];

export function countsOf(cards: BoardCard[]): string {
  const counted = WORDS.map(({ column, word }) => {
    const count = cards.filter((card) => card.column === column).length;
    const words = count === 1 && column === "needsYou" ? "needs you" : word;

    return { count, text: `${count} ${words}` };
  });

  return counted.flatMap(({ count, text }) => (count > 0 ? [text] : [])).join(", ");
}
