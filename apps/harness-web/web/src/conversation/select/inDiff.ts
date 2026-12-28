import { partOf, type Side, textOfSide } from "./diffs";
import { diffAround, isField, rangeInside, shadowOf } from "./ends";

type Pressed = { diff: HTMLElement; side: Side };

let pressed: Pressed | undefined;
let whole: Pressed | undefined;

export function wholeText(): string | undefined {
  const part = whole && partOf(whole.diff.dataset.diffId ?? "");

  return whole && part && textOfSide(part, whole.side);
}

export function wholeSide(diff: Element): Side | undefined {
  return whole?.diff === diff ? whole.side : undefined;
}

function clear(): void {
  if (whole) {
    shadowOf(whole.diff)?.host.removeAttribute("data-whole");
  }

  whole = undefined;
}

function sideOf(path: EventTarget[]): Side {
  const line = path.find((one) => one instanceof HTMLElement && "lineType" in one.dataset);
  const isRemoved = line instanceof HTMLElement && line.dataset.lineType === "change-deletion";

  return isRemoved ? "old" : "new";
}

function press(event: PointerEvent): void {
  const path = event.composedPath();
  const [target] = path;
  const diff = target instanceof Node ? diffAround(target) : null;

  if (event.button === 0) {
    clear();
    pressed = diff ? { diff, side: sideOf(path) } : undefined;
  }
}

function takeWhole(taken: Pressed): void {
  const root = shadowOf(taken.diff);
  const lines = root?.querySelector("[data-content]");

  clear();
  whole = taken;
  root?.host.setAttribute("data-whole", taken.side);

  if (lines) {
    getSelection()?.selectAllChildren(lines);
  }
}

function hear(event: KeyboardEvent): void {
  const isCommand = event.metaKey || event.ctrlKey;
  const key = event.key.toLowerCase();
  const text = wholeText();

  if (!pressed?.diff.isConnected || isField(document.activeElement)) {
    return;
  }

  if (isCommand && key === "a") {
    takeWhole(pressed);
  } else if (isCommand && key === "c" && text !== undefined) {
    void navigator.clipboard.writeText(text);
  } else if (key === "escape" && (whole || rangeInside(pressed.diff))) {
    clear();
    getSelection()?.empty();
  } else {
    return;
  }

  event.preventDefault();
  event.stopPropagation();
}

export function followDiff(): () => void {
  document.addEventListener("pointerdown", press, true);
  document.addEventListener("keydown", hear, true);

  return () => {
    document.removeEventListener("pointerdown", press, true);
    document.removeEventListener("keydown", hear, true);
  };
}
