import { intend, useSeen } from "../link/store";
import type { BoardBy, BoardCard, BoardPlace, BoardStep } from "../link/types";
import { closeOver, goOnAfterSwitch } from "../shell/over";
import { focusMessage } from "../shell/places";
import { goToNextAfter, setCurrent } from "./current";

const CARD = "[data-board] [data-card]";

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

  if (useSeen.getState().scope) {
    focusMessage();
  }

  intend({ kind: "board", act: { kind: "move", thread, to } });
}

export function groupBy(by: BoardBy): void {
  intend({ kind: "board", act: { kind: "groupBy", by } });
}

export function fold(board: string, isFolded: boolean): void {
  intend({ kind: "board", act: { kind: "fold", board, isFolded } });
}

export function moveBoard(board: string, step: BoardStep): void {
  intend({ kind: "board", act: { kind: "moveBoard", board, step } });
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

export function start(thread: number): void {
  if (useSeen.getState().scope) {
    focusMessage();
  }

  intend({ kind: "board", act: { kind: "start", thread } });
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
  const place = document.activeElement?.closest<HTMLElement>(CARD);
  const thread = Number(place?.dataset.card);
  const card = useSeen.getState().board.find((known) => known.thread === thread);

  if (card) {
    settle(card);
  }
}
