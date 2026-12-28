import { diffAround, entryAround, rangeInside } from "./ends";

type End = { node: Node; offset: number };
type Held = { anchor: End; focus: End };

let held: Held | undefined;

function endsNow(): Held | undefined {
  const selection = getSelection();
  const { anchorNode, anchorOffset = 0, focusNode, focusOffset = 0 } = selection ?? {};

  if (!anchorNode || !focusNode || entryAround(anchorNode) === undefined) {
    return undefined;
  }

  const diff = diffAround(anchorNode);
  const inside = diff === diffAround(focusNode) && diff ? rangeInside(diff) : undefined;

  if (inside) {
    const { startContainer, startOffset, endContainer, endOffset } = inside;

    return {
      anchor: { node: startContainer, offset: startOffset },
      focus: { node: endContainer, offset: endOffset },
    };
  }

  return {
    anchor: { node: anchorNode, offset: anchorOffset },
    focus: { node: focusNode, offset: focusOffset },
  };
}

function endAt(node: Node | null | undefined, offset: number): End | undefined {
  return node && entryAround(node) !== undefined ? { node, offset } : undefined;
}

function rowOf({ node }: End): Element | null {
  const root = node.getRootNode();
  const outside = root instanceof ShadowRoot ? root.host : node;
  const element = outside instanceof Element ? outside : outside.parentElement;

  return element?.closest("[data-entry]") ?? null;
}

function putBack(records: MutationRecord[]): void {
  if (!held) {
    return;
  }

  const { anchor, focus } = held;
  const rows = [rowOf(anchor), rowOf(focus)];

  const isTouched = records.some(({ removedNodes }) => {
    return [...removedNodes].some((node) => rows.some((row) => row && node.contains(row)));
  });

  if (!isTouched) {
    return;
  }

  const { anchorNode, anchorOffset = 0, focusNode, focusOffset = 0 } = getSelection() ?? {};
  const start = endAt(anchorNode, anchorOffset) ?? anchor;
  const stop = endAt(focusNode, focusOffset) ?? focus;

  if (start.node.isConnected && stop.node.isConnected) {
    held = { anchor: start, focus: stop };
    getSelection()?.setBaseAndExtent(start.node, start.offset, stop.node, stop.offset);
  } else {
    held = undefined;
    getSelection()?.empty();
  }
}

export function holdSelection(): () => void {
  const observer = new MutationObserver(putBack);

  const look = (): void => {
    held = endsNow();
  };

  observer.observe(document.body, { childList: true, subtree: true });
  document.addEventListener("selectionchange", look);
  document.addEventListener("pointerup", look, true);

  return () => {
    observer.disconnect();
    document.removeEventListener("selectionchange", look);
    document.removeEventListener("pointerup", look, true);
  };
}
