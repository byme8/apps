import { create } from "zustand";

import { release } from "../page/focus";
import { focusMessage, goBack } from "../shell/places";

const VIEW = "[data-usage]";

export const useUsage = create<{ isOpen: boolean }>()(() => ({ isOpen: false }));

let isFromPage = false;

export function isUsageOpen(): boolean {
  return useUsage.getState().isOpen;
}

export function openUsage(): void {
  const { activeElement } = document;

  isFromPage = activeElement instanceof HTMLIFrameElement;

  if (activeElement instanceof HTMLIFrameElement) {
    release(activeElement);
  }

  useUsage.setState({ isOpen: true });
}

export function closeUsage(): void {
  useUsage.setState({ isOpen: false });
}

export function toggleUsage(): void {
  if (isUsageOpen()) {
    closeUsage();
  } else {
    openUsage();
  }
}

export function leaveUsage(): void {
  if (isFromPage) {
    focusMessage();
  } else {
    goBack();
  }
}

export function isInUsage(target: EventTarget | null): boolean {
  return target instanceof Element && target.closest(VIEW) !== null;
}

export function focusUsage(): void {
  document.querySelector<HTMLElement>(VIEW)?.focus({ preventScroll: true });
}
