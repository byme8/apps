export type Box = { left: number; top: number; right: number; bottom: number };
export type Point = { x: number; y: number };
export type Anchor = { x: number; isLower: boolean; fromEdge: number };

const RIGHT_OF_POINTER = 6;
const BELOW_POINTER = 10;
const ENDLESS: Box = { left: -Infinity, top: -Infinity, right: Infinity, bottom: Infinity };

export function overlap(one: Box, other: Box): Box | null {
  const left = Math.max(one.left, other.left);
  const top = Math.max(one.top, other.top);
  const right = Math.min(one.right, other.right);
  const bottom = Math.min(one.bottom, other.bottom);

  return right > left && bottom > top ? { left, top, right, bottom } : null;
}

export function around(boxes: readonly Box[]): Box | null {
  const [first] = boxes;

  if (!first) {
    return null;
  }

  return boxes.reduce<Box>((all, box) => {
    return {
      left: Math.min(all.left, box.left),
      top: Math.min(all.top, box.top),
      right: Math.max(all.right, box.right),
      bottom: Math.max(all.bottom, box.bottom),
    };
  }, first);
}

function above(element: Element): Element | null {
  const root = element.getRootNode();

  return element.parentElement ?? (root instanceof ShadowRoot ? root.host : null);
}

function clipOf(node: Node): Box | null {
  let clip: Box | null = ENDLESS;
  let at = node instanceof Element ? node : node.parentElement;

  for (; at && clip; at = above(at)) {
    const { overflowX, overflowY } = getComputedStyle(at);
    const { left, top } = at.getBoundingClientRect();
    const isWide = overflowX === "visible";
    const isHigh = overflowY === "visible";
    const x = left + at.clientLeft;
    const y = top + at.clientTop;

    if (!isWide || !isHigh) {
      clip = overlap(clip, {
        left: isWide ? -Infinity : x,
        right: isWide ? Infinity : x + at.clientWidth,
        top: isHigh ? -Infinity : y,
        bottom: isHigh ? Infinity : y + at.clientHeight,
      });
    }
  }

  return clip;
}

export function shownRects(range: Range): Box[] {
  const clip = clipOf(range.commonAncestorContainer);

  return [...range.getClientRects()].flatMap((rect) => {
    const shown = clip && rect.width > 0 ? overlap(rect, clip) : null;

    return shown ? [shown] : [];
  });
}

function within(value: number, least: number, most: number): number {
  return Math.min(Math.max(value, least), most);
}

export function anchorAt(released: Point, selection: Box): Anchor {
  const y = within(released.y, selection.top, selection.bottom);
  const isLower = selection.bottom - y <= y - selection.top;

  return { x: released.x, isLower, fromEdge: y - (isLower ? selection.bottom : selection.top) };
}

export function beside(anchor: Anchor, selection: Box): Point {
  const edge = anchor.isLower ? selection.bottom : selection.top;

  return {
    x: within(anchor.x, selection.left, selection.right) + RIGHT_OF_POINTER,
    y: within(edge + anchor.fromEdge, selection.top, selection.bottom) + BELOW_POINTER,
  };
}
