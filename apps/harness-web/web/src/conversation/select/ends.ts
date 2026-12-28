export const DIFF = "[data-diff-id]";

export function diffAround(node: Node | null): HTMLElement | null {
  const root = node?.getRootNode();
  const outside = root instanceof ShadowRoot ? root.host : node;
  const element = outside instanceof Element ? outside : outside?.parentElement;

  return element?.closest<HTMLElement>(DIFF) ?? null;
}

export function shadowOf(diff: Element): ShadowRoot | null {
  return diff.querySelector("diffs-container")?.shadowRoot ?? null;
}

export function rangeInside(diff: Element): Range | undefined {
  const root = shadowOf(diff);
  const selection = getSelection();

  if (!root || !selection) {
    return undefined;
  }

  const [found] = selection.getComposedRanges({ shadowRoots: [root] });

  if (!found || !root.contains(found.startContainer) || !root.contains(found.endContainer)) {
    return undefined;
  }

  const range = new Range();

  range.setStart(found.startContainer, found.startOffset);
  range.setEnd(found.endContainer, found.endOffset);

  return range.collapsed ? undefined : range;
}

export function entryAround(node: Node | null): number | undefined {
  const root = node?.getRootNode();
  const outside = root instanceof ShadowRoot ? root.host : node;
  const element = outside instanceof Element ? outside : outside?.parentElement;
  const entry = element?.closest<HTMLElement>("[data-entry]")?.dataset.entry;

  return entry === undefined ? undefined : Number(entry);
}

export function isField(element: Element | null): element is HTMLElement {
  return element instanceof HTMLTextAreaElement || element instanceof HTMLInputElement;
}
