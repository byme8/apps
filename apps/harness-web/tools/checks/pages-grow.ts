import type { Browser } from "../../web/node_modules/@playwright/test";
import { startStub } from "./stub";

type Heights = { content: number; frame: number };

const VIEW = { viewport: { width: 1000, height: 800 } };
const OPENED_MS = 2_500;
const LATER_MS = 1_500;
const BOX = 600;
const HIGHEST_FILLED = 2_000;

async function heightsOf(browser: Browser, name: "opens" | "fills"): Promise<Heights[]> {
  const stub = await startStub({ rows: 3, pages: [3], page: name });
  const page = await browser.newPage(VIEW);
  const heights: Heights[] = [];

  await page.goto(stub.address);
  await page.locator("iframe").waitFor();

  for (const wait of [OPENED_MS, LATER_MS]) {
    await page.waitForTimeout(wait);

    const frame = page.frames().find((one) => one !== page.mainFrame());

    if (frame) {
      heights.push(
        await frame.evaluate(() => {
          return { content: document.body.scrollHeight, frame: window.innerHeight };
        }),
      );
    }
  }

  await page.close();
  await stub.stop();

  return heights;
}

export async function check(browser: Browser): Promise<string[]> {
  const [opened] = await heightsOf(browser, "opens");
  const [filled, later] = await heightsOf(browser, "fills");
  const faults: string[] = [];

  if (!opened || opened.content < BOX || opened.frame < opened.content) {
    faults.push(`a box that opens slowly is cut off: ${JSON.stringify(opened)}`);
  }

  if (!filled || filled.frame > HIGHEST_FILLED || filled.frame !== later?.frame) {
    faults.push(`a page of 100vh goes on growing: ${JSON.stringify([filled, later])}`);
  }

  return faults;
}
