import { tell } from "./tell";

const SCROLLS = ["auto", "scroll"];

function hasRoom(element: Element, distance: number): boolean {
  const { scrollLeft, scrollWidth, clientWidth } = element;
  const isRoot = element === document.scrollingElement;

  if (!isRoot && !SCROLLS.includes(getComputedStyle(element).overflowX)) {
    return false;
  }

  const first = getComputedStyle(element).direction === "rtl" ? clientWidth - scrollWidth : 0;
  const last = first + scrollWidth - clientWidth;

  return distance < 0 ? scrollLeft > first + 1 : scrollLeft < last - 1;
}

function turn(event: WheelEvent): void {
  const { deltaX, deltaY, ctrlKey, metaKey, defaultPrevented } = event;
  const isSideways = Math.abs(deltaX) > Math.abs(deltaY);

  if (!isSideways || ctrlKey || metaKey || defaultPrevented) {
    return;
  }

  const within = event.composedPath().filter((one) => one instanceof Element);

  if (!within.some((element) => hasRoom(element, deltaX))) {
    event.preventDefault();
    tell({ kind: "sideways", distance: deltaX });
  }
}

export function followSideways(): void {
  window.addEventListener("wheel", turn, { passive: false });
}
