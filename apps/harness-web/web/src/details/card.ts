import { create } from "zustand";

import { intend, useSeen } from "../link/store";
import { closeOver, openCardOver, useOver } from "../shell/over";
import { fits, type Place, placeOf } from "./place";

export const useRoomOfCard = create<{ room: number }>()(() => ({ room: 0 }));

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

  return isShown ? placeOf(room, isHidden, isOver) : "hidden";
}

export function toggleCard(): void {
  const { isDetailsHidden } = useSeen.getState();

  if (fits(useRoomOfCard.getState().room)) {
    intend({ kind: "keepDetails", isShown: isDetailsHidden });
  } else if (useOver.getState().isCardOver) {
    closeOver();
  } else {
    before = document.activeElement;
    openCardOver();
  }
}

export function placeBefore(): HTMLElement | null {
  return before instanceof HTMLElement && before !== document.body ? before : null;
}
