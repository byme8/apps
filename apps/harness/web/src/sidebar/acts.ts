import { intend, useSeen } from "../link/store";
import type { Intent, Place, ThreadItem } from "../link/types";
import { closeOverByClick, goOnAfterSwitch, goToMessage } from "../shell/over";
import { keyOfThread, setSpot } from "./cursor";

export type Opening = "look" | "click" | "enter";

export function openThread({ id, unavailable }: ThreadItem, by: Opening): void {
  setSpot(keyOfThread(id));

  if (unavailable !== null) {
    return;
  }

  intend({ kind: "open", thread: id });
  goOnAfterSwitch(by === "enter");

  if (by === "click") {
    closeOverByClick();
  } else if (by === "enter") {
    goToMessage();
  }
}

export function toggle(section: string): void {
  setSpot(section);

  if (useSeen.getState().finding.search.trim() === "") {
    intend({ kind: "toggle", section });
  }
}

export function fold(thread: number, isFolded: boolean): void {
  setSpot(keyOfThread(thread));
  intend({ kind: "foldThread", thread, isFolded });
}

export function remove(thread: number): void {
  intend({ kind: "remove", thread });
}

export function move(thread: number, place: Place): void {
  setSpot(keyOfThread(thread));
  intend({ kind: "move", thread, place });
}

export function moveGroup(group: number, step: Extract<Intent, { kind: "moveGroup" }>["step"]) {
  setSpot(`g:${String(group)}`);
  intend({ kind: "moveGroup", group, step });
}

export function turnAside({ id, isDraft, placed }: ThreadItem): void {
  if (isDraft || !(placed.isSettled || placed.canSettle)) {
    return;
  }

  setSpot(keyOfThread(id));
  intend({ kind: placed.isSettled ? "bringBack" : "settle", thread: id });
}

export function startAt(place: Extract<Intent, { kind: "newUnder" | "newIn" }>): void {
  intend(place);
  goOnAfterSwitch();
  goToMessage();
}
