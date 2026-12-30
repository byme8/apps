import { create } from "zustand";

import type { Seen } from "../link/apply";
import { intend, useSeen } from "../link/store";
import type { SidePanel, SidePanelAct } from "../link/types";

const useClosed = create<{ step: number | null }>()(() => ({ step: null }));

let openedIn: number | null = null;

function shownIn({ sidePanel, large }: Seen, closed: number | null): SidePanel | null {
  return large === null && sidePanel?.step !== closed ? sidePanel : null;
}

export function useSidePanel(): SidePanel | null {
  const closed = useClosed(({ step }) => step);

  return useSeen((seen) => shownIn(seen, closed));
}

export function isPanelOpen(): boolean {
  return shownIn(useSeen.getState(), useClosed.getState().step) !== null;
}

function ask(act: SidePanelAct): void {
  const { scope } = useSeen.getState();

  if (scope) {
    intend({ kind: "sidePanel", thread: scope.thread, act });
  }
}

function open(act: SidePanelAct): void {
  openedIn = isPanelOpen() ? null : (useSeen.getState().scope?.thread ?? null);
  useClosed.setState({ step: null });
  ask(act);
}

export function wasOpenedByUser(thread: number): boolean {
  const isIt = openedIn === thread;

  openedIn = null;

  return isIt;
}

export function showFile(path: string): void {
  open({ kind: "showFile", path });
}

export function showContext(entry: number): void {
  const { scope } = useSeen.getState();

  if (scope) {
    open({ kind: "showContext", scope, entry });
  }
}

export function goBack(): void {
  ask({ kind: "back" });
}

export function goForward(): void {
  ask({ kind: "forward" });
}

export function close(): void {
  useClosed.setState({ step: useSeen.getState().sidePanel?.step ?? null });
  ask({ kind: "close" });
}
