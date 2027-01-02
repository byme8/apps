import { intend, useSeen } from "../link/store";
import type { BoardCard } from "../link/types";
import { closeOver, goOnAfterSwitch } from "../shell/over";
import { besideOf, currentCard, setCurrent } from "./current";

const BOARD = "[data-board]";

export function switchTo(isOn: boolean): void {
  intend({ kind: "board", act: { kind: "switch", isOn } });
}

export function showBoard(): void {
  if (useSeen.getState().scope) {
    closeOver();
    intend({ kind: "board", act: { kind: "showBoard" } });
    goOnAfterSwitch();
  }
}

export function showMain(): void {
  const { scope, apparatus } = useSeen.getState();

  if (apparatus.main !== null && scope?.thread !== apparatus.main) {
    closeOver();
    intend({ kind: "board", act: { kind: "showMain" } });
    goOnAfterSwitch();
  }
}

export function openCard(thread: number): void {
  closeOver();
  setCurrent(thread);
  intend({ kind: "open", thread });
  goOnAfterSwitch();
}

export function finish(thread: number): void {
  const { board } = useSeen.getState();

  setCurrent(besideOf(board, thread, board));
  intend({ kind: "board", act: { kind: "done", thread } });
}

export function settle({ thread, canSettle }: BoardCard): void {
  if (canSettle) {
    setCurrent(thread);
    intend({ kind: "settle", thread });
  }
}

export function settleCurrent(): void {
  const card = currentCard();

  if (card && document.activeElement?.closest(BOARD)) {
    settle(card);
  }
}
