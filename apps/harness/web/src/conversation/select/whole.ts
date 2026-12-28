import { useSeen } from "../../link/store";
import { useFolds, visible } from "../folds";
import { entryAround } from "./ends";
import { keysBetween } from "./keep";
import { selectedText } from "./text";

const LONGEST_WAIT_MS = 5_000;
const LOOK_AGAIN_MS = 30;

function expected(): readonly string[] {
  const selection = getSelection();
  const one = entryAround(selection?.anchorNode ?? null);
  const other = entryAround(selection?.focusNode ?? null);

  if (one === undefined || other === undefined || one === other) {
    return [];
  }

  const ends = { from: Math.min(one, other), to: Math.max(one, other) };

  return keysBetween(visible(useSeen.getState(), useFolds.getState()), ends);
}

function isWhole(): boolean {
  const wanted = expected();

  if (wanted.length === 0) {
    return true;
  }

  const range = getSelection()?.getRangeAt(0);

  const drawn = [...document.querySelectorAll<HTMLElement>("[data-entry]")]
    .filter((row) => range?.intersectsNode(row))
    .map((row) => row.dataset.entry);

  return drawn.length === wanted.length && drawn.every((entry, at) => entry === wanted[at]);
}

async function whenWhole(): Promise<Blob> {
  const end = performance.now() + LONGEST_WAIT_MS;

  while (!isWhole()) {
    if (performance.now() > end) {
      getSelection()?.empty();

      throw new Error("The selection was never drawn whole.");
    }

    await new Promise((done) => setTimeout(done, LOOK_AGAIN_MS));
  }

  return new Blob([selectedText()], { type: "text/plain" });
}

export function copiesLater(): boolean {
  if (isWhole()) {
    return false;
  }

  const item = new ClipboardItem({ "text/plain": whenWhole() });

  void navigator.clipboard.write([item]).catch(() => getSelection()?.empty());

  return true;
}
