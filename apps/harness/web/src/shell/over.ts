import { useSyncExternalStore } from "react";
import { create } from "zustand";

import { useSeen } from "../link/store";
import { focusMessage, isNowhere } from "./places";

const NARROW = matchMedia("(width < 640px)");

type Over = { isOver: boolean; isCardOver: boolean };

const NOTHING_OVER: Over = { isOver: false, isCardOver: false };

export const useOver = create<Over>()(() => NOTHING_OVER);

let goesOn = false;

function followWidth(changed: () => void): () => void {
  NARROW.addEventListener("change", changed);

  return () => NARROW.removeEventListener("change", changed);
}

export function isNarrow(): boolean {
  return NARROW.matches;
}

export function useNarrow(): boolean {
  return useSyncExternalStore(followWidth, isNarrow);
}

export function isSidebarHidden(): boolean {
  return isNarrow() || useSeen.getState().apparatus.isOn;
}

export function useSidebarHidden(): boolean {
  const isOn = useSeen(({ apparatus }) => apparatus.isOn);

  return useNarrow() || isOn;
}

export function isAnyOver(): boolean {
  const { isOver, isCardOver } = useOver.getState();

  return isOver || isCardOver;
}

export function openOver(): void {
  useOver.setState({ isOver: true, isCardOver: false });
}

export function openCardOver(): void {
  useOver.setState({ isOver: false, isCardOver: true });
}

export function closeOver(): void {
  useOver.setState(NOTHING_OVER);
}

function dropDouble(event: MouseEvent): void {
  if (event.detail === 2) {
    event.preventDefault();
    event.stopPropagation();
  }
}

export function closeOverByClick(): void {
  if (isAnyOver()) {
    closeOver();
    document.addEventListener("mousedown", dropDouble, { capture: true, once: true });
  }
}

export function goToMessage(): void {
  if (isAnyOver()) {
    closeOver();
  } else {
    focusMessage();
  }
}

export function goOnAfterSwitch(isWanted = true): void {
  goesOn = isWanted;
}

function focusIfNowhere(): void {
  if (isNowhere() && !useSeen.getState().dialog) {
    focusMessage();
  }
}

export function followOver(): void {
  followWidth(() => {
    if (!isSidebarHidden()) {
      useOver.setState({ isOver: false });
    }

    setTimeout(focusIfNowhere);
  });

  useSeen.subscribe(({ scope, isListed, apparatus }, before) => {
    const hasSwitched = apparatus.isOn !== before.apparatus.isOn;

    if (hasSwitched) {
      useOver.setState({ isOver: false });
    }

    if (!scope && before.scope) {
      useOver.setState({ isCardOver: false });
    }

    if (scope?.thread !== before.scope?.thread) {
      setTimeout(goesOn ? goToMessage : focusIfNowhere);
      goesOn = false;
    } else if (hasSwitched || isListed !== before.isListed) {
      setTimeout(focusIfNowhere);
    }
  });
}
