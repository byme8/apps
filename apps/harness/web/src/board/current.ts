import { create } from "zustand";

import { useSeen } from "../link/store";
import type { BoardCard } from "../link/types";

const useSpot = create<{ thread: number | null }>()(() => ({ thread: null }));

export function setCurrent(thread: number | null): void {
  useSpot.setState({ thread });
}

export function currentOf(cards: BoardCard[], spot: number | null): number | null {
  const isThere = cards.some(({ thread }) => thread === spot);

  return isThere ? spot : (cards[0]?.thread ?? null);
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

export function followCurrent(): void {
  useSeen.subscribe(({ scope, board, apparatus }, before) => {
    const { thread } = useSpot.getState();
    const isGone = board !== before.board && !board.some((card) => card.thread === thread);

    if (scope && scope.thread !== before.scope?.thread && scope.thread !== apparatus.main) {
      setCurrent(scope.thread);
    } else if (thread !== null && isGone && before.board.some((card) => card.thread === thread)) {
      setCurrent(besideOf(before.board, thread, board));
    }
  });
}
