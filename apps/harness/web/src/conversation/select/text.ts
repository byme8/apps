import { withPatches } from "./diffs";
import { diffAround, isField, rangeInside } from "./ends";
import { wholeText } from "./inDiff";

type Kept = { text: string; range: Range | undefined };

let lastPressed: HTMLElement | null = null;
let keptForMenu: Kept | undefined;

export function pressedDiff(): HTMLElement | null {
  return lastPressed?.isConnected ? lastPressed : null;
}

function linesIn(range: Range): string {
  const part = range.cloneContents();
  const lines = [...part.querySelectorAll("[data-line]")];
  const texts = lines.map(({ textContent }) => textContent.replace(/\n$/, ""));

  return lines.length > 0 ? texts.join("\n") : range.toString();
}

function textInDiff(): string {
  const range = lastPressed?.isConnected ? rangeInside(lastPressed) : undefined;

  return range ? linesIn(range) : "";
}

export function selectedText(): string {
  return wholeText() ?? (textInDiff() || withPatches(String(getSelection() ?? "")));
}

export function textForMenu(): string {
  return keptForMenu?.text ?? selectedText();
}

function press(event: PointerEvent): void {
  const [target] = event.composedPath();
  const selection = getSelection();

  if (event.button === 2 || event.ctrlKey) {
    const text = selectedText();
    const range = selection?.rangeCount ? selection.getRangeAt(0).cloneRange() : undefined;

    keptForMenu = text === "" ? undefined : { text, range };

    return;
  }

  keptForMenu = undefined;
  lastPressed = target instanceof Node ? diffAround(target) : null;
}

function restore(): void {
  const range = keptForMenu?.range;

  if (range && !range.collapsed) {
    getSelection()?.setBaseAndExtent(
      range.startContainer,
      range.startOffset,
      range.endContainer,
      range.endOffset,
    );
  }
}

export function followSelection(copiesLater: () => boolean): () => void {
  const copy = (event: ClipboardEvent): void => {
    const text = isField(document.activeElement) ? "" : selectedText();

    if (text !== "" && copiesLater()) {
      event.preventDefault();
    } else if (text !== "") {
      event.preventDefault();
      event.clipboardData?.setData("text/plain", text);
    }
  };

  document.addEventListener("pointerdown", press, true);
  document.addEventListener("contextmenu", restore, true);
  document.addEventListener("copy", copy);

  return () => {
    document.removeEventListener("pointerdown", press, true);
    document.removeEventListener("contextmenu", restore, true);
    document.removeEventListener("copy", copy);
  };
}
