import { create } from "zustand";

import { useSeen } from "../link/store";
import type { BoardCard, BoardColumn } from "../link/types";

const useSpot = create<{ thread: number | null }>()(() => ({ thread: null }));

let leaving: number | null = null;

export function goToNextAfter(thread: number | null): void {
  leaving = thread;
}

export function setCurrent(thread: number | null): void {
  useSpot.setState({ thread });
}

function holderOf(cards: BoardCard[], spot: number | null): number | null {
  const own = cards.find(({ thread }) => thread === spot);
  const holder = own ?? cards.find(({ below }) => below.some(({ thread }) => thread === spot));

  return holder?.thread ?? null;
}

export function currentOf(cards: BoardCard[], spot: number | null): number | null {
  return holderOf(cards, spot) ?? cards[0]?.thread ?? null;
}

export function besideOf(cards: BoardCard[], thread: number, kept: BoardCard[]): number | null {
  const gone = cards.find((card) => card.thread === thread);
  const column = cards.filter((card) => card.column === gone?.column);
  const at = column.findIndex((card) => card.thread === thread);
  const near = [...column.slice(at + 1), ...column.slice(0, Math.max(at, 0)).reverse()];
  const found = near.find((card) => kept.some((other) => other.thread === card.thread));

  return found?.thread ?? null;
}

export function useCurrent(): number | null {
  const spot = useSpot(({ thread }) => thread);

  return useSeen(({ board }) => currentOf(board, spot));
}

export function currentCard(): BoardCard | undefined {
  const { board } = useSeen.getState();
  const current = currentOf(board, useSpot.getState().thread);

  return board.find(({ thread }) => thread === current);
}

function columnOf(cards: BoardCard[], thread: number): BoardColumn | undefined {
  return cards.find((card) => card.thread === thread)?.column;
}

function followLeaving(before: BoardCard[], now: BoardCard[], thread: number): void {
  if (columnOf(before, thread) !== columnOf(now, thread)) {
    leaving = null;
    setCurrent(besideOf(before, thread, now) ?? thread);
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
      setCurrent(besideOf(before.board, held, board));
    }
  });
}
