import { focusOn } from "@nobs/ui-kit-web/place";
import { flushSync } from "react-dom";

import { intend, useSeen } from "../link/store";
import { close, isPanelOpen, useSidePanel } from "../panel/open";
import { closeOver, openCardOver, useOver } from "../shell/over";
import { fits, type Place, placeOf, useRoomOfCard } from "./place";

let before: Element | null = null;

export function measured(room: number): void {
  useRoomOfCard.setState({ room });

  if (fits(room) && useOver.getState().isCardOver) {
    closeOver();
  }
}

export function useCardPlace(): Place {
  const room = useRoomOfCard((card) => card.room);
  const isOver = useOver(({ isCardOver }) => isCardOver);
  const isHidden = useSeen((seen) => seen.isDetailsHidden);
  const isShown = useSeen(({ details, large }) => details !== null && large === null);

  const isTaken = useSidePanel() !== null;

  return isShown && !isTaken ? placeOf(room, isHidden, isOver) : "hidden";
}

function openOver(): void {
  before = document.activeElement;
  openCardOver();
}

function showInstead(): void {
  flushSync(close);

  if (!fits(useRoomOfCard.getState().room)) {
    setTimeout(openOver);
  } else if (useSeen.getState().isDetailsHidden) {
    intend({ kind: "keepDetails", isShown: true });
  }
}

export function toggleCard(): void {
  const { isDetailsHidden } = useSeen.getState();

  if (isPanelOpen()) {
    showInstead();
  } else if (fits(useRoomOfCard.getState().room)) {
    intend({ kind: "keepDetails", isShown: isDetailsHidden });
  } else if (useOver.getState().isCardOver) {
    closeOver();
  } else {
    openOver();
  }
}

export function placeBefore(): HTMLElement | null {
  return before instanceof HTMLElement && before !== document.body ? before : null;
}

export function leaveOver(): void {
  if (useOver.getState().isCardOver) {
    focusOn(placeBefore());
    closeOver();
  }
}
