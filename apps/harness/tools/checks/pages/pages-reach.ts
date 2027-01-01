import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say, untilIdle } from "../app";
import { focusedIn, settle, tabTo, untilFocused } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { framesIn, openLarge, showPage } from "../support/pages/shown";
import { same } from "../support/threads";

const STOPS = ["Zoom out", "Zoom 100%, back to 100%", "Zoom in", "Reload"];
const SMALLEST = { width: 480, height: 360 };
const BACK = "Back to conversation";
const OPEN = "Open large";

const PAGE = `<h1>A page</h1><button>In the page</button>
  <p style="height: 900px"></p><script>
    document.querySelector("button").onclick = () => harness.offer("asked");
  </script>`;

async function ringOf(button: Locator): Promise<string> {
  return button.evaluate((element) => {
    const { boxShadow, outlineStyle, outlineWidth } = getComputedStyle(element);

    return `${boxShadow} ${outlineStyle} ${outlineWidth}`;
  });
}

async function outOfSight(page: Page): Promise<string[]> {
  const { width, height } = page.viewportSize() ?? SMALLEST;
  const faults: string[] = [];

  for (const button of await page.locator("section:has([data-back])").getByRole("button").all()) {
    const box = await button.boundingBox();

    const isInSight =
      box !== null &&
      box.x >= 0 &&
      box.y >= 0 &&
      box.x + box.width <= width &&
      box.y + box.height <= height;

    faults.push(...(isInSight ? [] : [`a button lies at ${JSON.stringify(box)}`]));
  }

  return faults;
}

async function through(page: Page): Promise<string[]> {
  const back = page.getByRole("button", { name: BACK });
  const withRing = await ringOf(back);

  await page.keyboard.press("Tab");
  await settle(page);

  const without = await ringOf(back);
  const stops = [await focusedIn(page)];

  for (let stop = 1; stop < STOPS.length; stop += 1) {
    await page.keyboard.press("Tab");
    await settle(page);
    stops.push(await focusedIn(page));
  }

  await page.keyboard.press("Tab");

  const inFrame = await framesIn(page, "large").evaluate((one) => one === document.activeElement);

  return [
    ...same("a ring around Back", withRing !== without, true),
    ...same("the stops after Back", stops.join(", "), STOPS.join(", ")),
    ...same("the last stop is the page", inFrame, true),
  ];
}

async function reached(page: Page, app: App): Promise<string[]> {
  await showPage(page, app, PAGE);
  await settle(page);

  const open = page.getByRole("button", { name: OPEN });

  await tabTo(page, OPEN, "Shift+Tab");

  await settle(page);

  const seen = await open.evaluate((element) => getComputedStyle(element).opacity);

  await page.keyboard.press("Enter");
  await untilFocused(page, BACK);
  await settle(page);

  const view = page.getByRole("region", { name: "Gone" });
  const names = await view.ariaSnapshot();
  const faults = [...(await outOfSight(page)), ...(await through(page))];

  await page.keyboard.press("Escape");
  await view.waitFor({ state: "detached" });
  await untilFocused(page, OPEN);

  return [
    ...faults,
    ...same("Open large is seen with the focus", seen, "1"),
    ...same("names", /button "Reload"/.test(names) && /heading "Gone"/.test(names), true),
    ...same("the frame has a name", await page.locator('iframe[title="Gone"]').count(), 1),
  ];
}

async function byButton(page: Page): Promise<string[]> {
  await say(page, "page-file");
  await untilIdle(page, "for bars in another colour");
  await tabTo(page, "Open page build.html", "Shift+Tab");
  await page.keyboard.press("Enter");
  await untilFocused(page, BACK);
  await framesIn(page, "large").contentFrame().getByText("crate-40").waitFor();
  await page.keyboard.press("Enter");
  await untilFocused(page, "Open page build.html");

  return [];
}

async function used(page: Page, app: App): Promise<string[]> {
  await showPage(page, app, PAGE);
  await openLarge(page);
  await framesIn(page, "large").contentFrame().getByRole("button").click();
  await untilFocused(page, "Message");

  return same(
    "an offer from the large view",
    await page.getByRole("textbox", { name: "Message" }).inputValue(),
    "asked",
  );
}

const CASES: Case[] = [
  { name: "wide", look: { width: 1_280 }, play: reached },
  { name: "smallest", look: SMALLEST, play: reached },
  { name: "Open page", play: byButton },
  { name: "Open page, smallest", look: SMALLEST, play: byButton },
  { name: "used", play: used },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
