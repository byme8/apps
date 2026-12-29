import type { Frame, Page } from "../../web/node_modules/@playwright/test";
import { areaOf } from "./area";
import type { Subject } from "./subjects";

const LONGEST_WAIT_MS = 30_000;
const LOOK_AGAIN_MS = 200;
const SAME_LOOKS = 3;

const TOLD_WITH_TIME =
  '[data-usage], [data-slot="usage-popup"], [data-slot="tooltip-popup"], ' +
  '[aria-label="Thread details"]';

async function untilFrameMeasured(frame: Frame, page: Page): Promise<void> {
  await frame.waitForLoadState("load");

  if (await isInReply(frame, page)) {
    await frame.waitForFunction(
      () => Math.abs(document.documentElement.offsetHeight - window.innerHeight) <= 1,
    );
  }
}

async function isInReply(frame: Frame, page: Page): Promise<boolean> {
  if (frame.parentFrame() !== page.mainFrame()) {
    return false;
  }

  const element = await frame.frameElement();

  return element.evaluate((node) => (node as Element).closest("[data-entry]") !== null);
}

export async function untilMeasured(page: Page): Promise<void> {
  for (const frame of page.frames()) {
    try {
      await untilFrameMeasured(frame, page);
    } catch (error) {
      if (!frame.isDetached()) {
        throw error;
      }
    }
  }
}

type Options = { animations?: "disabled" };

function sameTime(places: Element[]): void {
  for (const place of places) {
    const texts = document.createTreeWalker(place, NodeFilter.SHOW_TEXT);

    while (texts.nextNode()) {
      const { currentNode: text } = texts;
      const said = text.nodeValue ?? "";
      const same = said.replaceAll(/\b\d{1,2}:\d{2}\b/g, "10:00");

      if (same !== said) {
        text.nodeValue = same;
      }
    }
  }
}

async function look(page: Page, subject: Subject, options: Options = {}): Promise<Buffer> {
  await page.locator(TOLD_WITH_TIME).evaluateAll(sameTime);

  const clip = await areaOf(page, subject);

  return page.screenshot({ ...options, ...(clip ? { clip } : {}) });
}

export async function stillPicture(page: Page, subject: Subject): Promise<Buffer> {
  const end = Date.now() + LONGEST_WAIT_MS;
  let last = await look(page, subject);
  let same = 1;

  while (same < SAME_LOOKS) {
    if (Date.now() > end) {
      throw new Error("the picture never came to rest");
    }

    await Bun.sleep(LOOK_AGAIN_MS);

    const next = await look(page, subject);

    same = next.equals(last) ? same + 1 : 1;
    last = next;
  }

  return last;
}

export async function calmPicture(page: Page, subject: Subject): Promise<Buffer> {
  await Bun.sleep(LOOK_AGAIN_MS * SAME_LOOKS);

  return look(page, subject, { animations: "disabled" });
}
