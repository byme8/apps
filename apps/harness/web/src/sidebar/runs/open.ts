import { intend, useSeen } from "../../link/store";
import type { RunItem } from "../../link/types";
import { closeOver, closeOverByClick, goOnAfterSwitch } from "../../shell/over";
import { setSpot } from "../cursor";
import { keyOfRun } from "./key";

export function openRun(run: RunItem, isByClick: boolean): void {
  const { thread, id } = run;

  setSpot(keyOfRun(run));

  if (useSeen.getState().scope?.thread !== thread) {
    intend({ kind: "open", thread });
    goOnAfterSwitch(false);
  }

  intend({ kind: "show", scope: { thread, subAgent: id } });

  if (isByClick) {
    closeOverByClick();
  } else {
    closeOver();
  }
}
