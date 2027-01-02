import { create } from "zustand";

import type { Seen } from "../link/apply";
import { intend, intendHere, useSeen } from "../link/store";
import type { PinnedItem, SidePanel, SidePanelAct } from "../link/types";

const useClosed = create<{ step: number | null }>()(() => ({ step: null }));

let openedIn: number | null = null;
let isComingBack = false;
let pinOfRow: string | null = null;

export function followPanel(): void {
  useSeen.subscribe(({ scope }, before) => {
    if (scope?.thread !== before.scope?.thread) {
      isComingBack = false;
      pinOfRow = null;
    }
  });
}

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
  const isOpen = isPanelOpen();

  openedIn = isOpen ? null : (useSeen.getState().scope?.thread ?? null);
  pinOfRow = isOpen ? pinOfRow : null;
  isComingBack = false;
  useClosed.setState({ step: null });
  ask(act);
}

export function wasOpenedByUser(thread: number): boolean {
  const isIt = openedIn === thread;

  openedIn = null;

  return isIt;
}

export function comesBack(): boolean {
  const isIt = isComingBack;

  isComingBack = false;

  return isIt;
}

export function sameName(name: string): string {
  return name.trim().split(/\s+/).join(" ").toLowerCase();
}

export function rowOfPin(): HTMLElement | null {
  const rows = [...document.querySelectorAll<HTMLElement>("[data-pin]")];
  const wanted = pinOfRow === null ? null : sameName(pinOfRow);

  return rows.find(({ dataset }) => sameName(dataset.pin ?? "") === wanted) ?? null;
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

export function showPin({ kind, name }: PinnedItem, hasFocus: boolean): void {
  open({ kind: kind === "page" ? "showPage" : "showNote", name });
  pinOfRow = hasFocus ? name : null;
}

export function openLarge(entry: number): void {
  isComingBack = true;
  intendHere((thread) => ({ kind: "openPage", thread, entry }));
}

export function pin(entry: number): void {
  ask({ kind: "pinPage", entry });
}

export function pinNote(entry: number, name: string): void {
  ask({ kind: "pinNote", entry, name });
}

export function unpin(name: string, entry: number | null): void {
  ask({ kind: "unpin", name, entry });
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

export function closeIfOver(): void {
  const panel = document.querySelector("[data-side-panel]");

  if (panel && getComputedStyle(panel).position === "absolute") {
    close();
  }
}
