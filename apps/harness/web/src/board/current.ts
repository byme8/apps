import { create } from "zustand";

import { useSeen } from "../link/store";
import type { BoardCard, BoardColumn } from "../link/types";
import { useNarrow } from "../shell/over";
import { type Row, rowOf } from "./lanes/rows";
import { STACK } from "./words";

const useSpot = create<{ thread: number | null; row: Row | null }>()(() => ({
  thread: null,
  row: null,
}));

let leaving: number | null = null;

export function goToNextAfter(thread: number | null): void {
  leaving = thread;
}

export function setCurrent(thread: number | null): void {
  useSpot.setState({ thread, row: null });
}

export function setRow(row: Row): void {
  useSpot.setState({ row });
}

function holderOf(cards: BoardCard[], spot: number | null): number | null {
  const own = cards.find(({ thread }) => thread === spot);
  const holder = own ?? cards.find(({ below }) => below.some(({ thread }) => thread === spot));

  return holder?.thread ?? null;
}

function firstOf(cards: BoardCard[], isStack: boolean): BoardCard | undefined {
  const columns = isStack ? STACK.map(({ column }) => column) : [];
  const first = columns.find((column) => cards.some((card) => card.column === column));

  return cards.find(({ column }) => first === undefined || column === first);
}

export function currentOf(cards: BoardCard[], spot: number | null, isStack = false): number | null {
  return holderOf(cards, spot) ?? firstOf(cards, isStack)?.thread ?? null;
}

function besideIn(cards: BoardCard[], at: number, kept: BoardCard[]): number | null {
  const near = [...cards.slice(at + 1), ...cards.slice(0, Math.max(at, 0)).reverse()];
  const found = near.find((card) => kept.some((other) => other.thread === card.thread));

  return found?.thread ?? null;
}

export function besideOf(cards: BoardCard[], thread: number, kept: BoardCard[]): number | null {
  const gone = cards.find((card) => card.thread === thread);
  const board = cards.filter((card) => card.board === (gone?.board ?? null));
  const column = board.filter((card) => card.column === gone?.column);
  const placeIn = (among: BoardCard[]) => among.findIndex((card) => card.thread === thread);
  const isGrouped = typeof gone?.board === "string";

  return (
    besideIn(column, placeIn(column), kept) ??
    (isGrouped ? besideIn(board, placeIn(board), kept) : null)
  );
}

export function useCurrent(): number | null {
  const spot = useSpot(({ thread }) => thread);
  const isStack = useNarrow();

  return useSeen(({ board }) => currentOf(board, spot, isStack));
}

export function useHomeRow(current: number | null): Row | null {
  const row = useSpot((spot) => spot.row);
  const cards = useSeen((seen) => seen.board);
  const { lanes } = useSeen((seen) => seen.boardLanes);
  const isStack = useNarrow();
  const card = cards.find(({ thread }) => thread === current);

  return rowOf({ row, card, cards, lanes, isStack });
}

function columnOf(cards: BoardCard[], thread: number): BoardColumn | undefined {
  return cards.find((card) => card.thread === thread)?.column;
}

function stand(thread: number | null): void {
  useSpot.setState({ thread });
}

function followLeaving(before: BoardCard[], now: BoardCard[], thread: number): void {
  if (columnOf(before, thread) !== columnOf(now, thread)) {
    leaving = null;
    stand(besideOf(before, thread, now) ?? thread);
  }
}

export function followCurrent(): void {
  useSeen.subscribe(({ scope, board, apparatus }, before) => {
    const { thread } = useSpot.getState();
    const isGone = board !== before.board && holderOf(board, thread) === null;
    const held = holderOf(before.board, thread);

    if (scope && scope.thread !== before.scope?.thread && scope.thread !== apparatus.main) {
      setCurrent(scope.thread);
    } else if (!scope && thread !== null && thread === leaving) {
      followLeaving(before.board, board, thread);
    } else if (isGone && held !== null) {
      stand(besideOf(before.board, held, board));
    }
  });
}
