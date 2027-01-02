import { intend, useSeen } from "../link/store";
import type { BoardCard, BoardPlace } from "../link/types";
import { closeOver, goOnAfterSwitch } from "../shell/over";
import { focusMessage } from "../shell/places";
import { currentCard, goToNextAfter, setCurrent } from "./current";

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

export function moveTo(thread: number, to: BoardPlace): void {
  goToNextAfter(useSeen.getState().scope ? null : thread);
  intend({ kind: "board", act: { kind: "move", thread, to } });
}

export function look(thread: number): void {
  intend({ kind: "board", act: { kind: "look", thread } });
}

export function go(thread: number, isSure: boolean): void {
  goToNextAfter(useSeen.getState().scope ? null : thread);

  if (useSeen.getState().scope) {
    focusMessage();
  }

  intend({ kind: "board", act: { kind: "go", thread, isSure } });
}

export function keepBack(): void {
  goToNextAfter(null);
  intend({ kind: "board", act: { kind: "keepBack" } });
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
