import type { Page } from "../../web/node_modules/@playwright/test";
import type { Subject } from "./subjects";

type Box = { left: number; top: number; right: number; bottom: number };
type Area = { x: number; y: number; width: number; height: number };

const MARGIN = 12;
const LONGEST_WAIT_MS = 5_000;
const LOOK_AGAIN_MS = 100;
const FLOATING = '[data-slot$="-popup"]';

function boxesOf(elements: Element[]): Box[] {
  const inside = (one: Box, { left, top, right, bottom }: Box): Box => ({
    left: Math.max(one.left, left),
    top: Math.max(one.top, top),
    right: Math.min(one.right, right),
    bottom: Math.min(one.bottom, bottom),
  });

  const seenOf = (element: Element): Box => {
    const view = { left: 0, top: 0, right: innerWidth, bottom: innerHeight };
    let seen = inside(element.getBoundingClientRect(), view);
    let { position } = getComputedStyle(element);
    let around = element.parentElement;

    while (around && position !== "fixed") {
      const style = getComputedStyle(around);
      const holds = position !== "absolute" || style.position !== "static";

      if (holds && style.overflow !== "visible") {
        seen = inside(seen, around.getBoundingClientRect());
      }

      position = holds ? style.position : position;
      around = around.parentElement;
    }

    return seen;
  };

  return elements
    .flatMap((element) => [element, ...element.querySelectorAll("*")])
    .filter((element) =>
      element.checkVisibility({ opacityProperty: true, visibilityProperty: true }),
    )
    .map(seenOf)
    .filter(({ left, top, right, bottom }) => right - left > 1 && bottom - top > 1);
}

async function boxesIn(page: Page, part: string): Promise<Box[]> {
  const end = Date.now() + LONGEST_WAIT_MS;
  let boxes = await page.locator(part).evaluateAll(boxesOf);

  while (boxes.length === 0) {
    if (Date.now() > end) {
      throw new Error(`the subject is not in the window: ${part}`);
    }

    await Bun.sleep(LOOK_AGAIN_MS);
    boxes = await page.locator(part).evaluateAll(boxesOf);
  }

  return boxes;
}

export async function areaOf(page: Page, subject: Subject): Promise<Area | undefined> {
  if (subject === "window") {
    return undefined;
  }

  const named = await Promise.all(subject.map((part) => boxesIn(page, part)));
  const floating = await page.locator(FLOATING).evaluateAll(boxesOf);
  const boxes = [...named.flat(), ...floating];
  const { width, height } = page.viewportSize() ?? { width: Infinity, height: Infinity };

  const x = Math.max(0, Math.floor(Math.min(...boxes.map(({ left }) => left)) - MARGIN));
  const y = Math.max(0, Math.floor(Math.min(...boxes.map(({ top }) => top)) - MARGIN));
  const right = Math.min(width, Math.ceil(Math.max(...boxes.map((box) => box.right)) + MARGIN));
  const bottom = Math.min(height, Math.ceil(Math.max(...boxes.map((box) => box.bottom)) + MARGIN));

  return { x, y, width: right - x, height: bottom - y };
}
