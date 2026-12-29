import type { Page } from "../../web/node_modules/@playwright/test";

const ALMOST = 8;
const SETTLE_MS = 300;

function toEnd(places: Element[], within: number): void {
  for (const place of places) {
    const left = place.scrollHeight - place.clientHeight - place.scrollTop;

    if (getComputedStyle(place).overflowY === "auto" && left <= within) {
      place.scrollTop = place.scrollHeight;
    }
  }
}

export async function scrollToEnd(page: Page, within = Number.MAX_SAFE_INTEGER): Promise<void> {
  await page.waitForTimeout(SETTLE_MS);
  await page.locator('[data-testid="conversation"] div').evaluateAll(toEnd, within);
}

export function endWhereAlmostThere(page: Page): Promise<void> {
  return scrollToEnd(page, ALMOST);
}
