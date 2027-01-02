import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import { settle } from "../support/acting";
import { is, WIDE } from "../support/around";
import { type Case, playAll } from "../support/cases";
import { contentOf, sidePanel } from "../support/panel";

const NAME = "Release steps";

const field = (page: Page) => page.getByRole("textbox", { name: "Name of the note" });
const pin = (page: Page) => page.getByRole("button", { name: "Pin the response" }).last();
const row = (page: Page, name: string) => page.getByRole("button", { name: `Note ${name}` });
const focused = (page: Page) => () => page.locator("*:focus").getAttribute("aria-label");

async function naming(page: Page): Promise<void> {
  await say(page, "note-to-pin");
  await untilIdle(page, "to keep these steps at hand");
  await settle(page);
  await pin(page).click();
  await field(page).and(page.locator(":focus")).waitFor();
}

async function pinned(page: Page): Promise<string[]> {
  await naming(page);

  const faults = await is("the offered name", () => field(page).inputValue(), NAME);

  await page.keyboard.press("Escape");
  faults.push(...(await is("Escape leads back", focused(page), "Pin the response")));
  await page.keyboard.press("Enter");
  await field(page).and(page.locator(":focus")).waitFor();
  await page.keyboard.press("Enter");
  await row(page, NAME).waitFor();

  const label = `Pinned as ${NAME}. Unpin`;

  faults.push(...(await is("the focus stays on the pin", focused(page), label)));
  await page.reload();
  await row(page, NAME).click();
  await contentOf(page).getByText("has to be in the keychain").waitFor();

  await sidePanel(page)
    .getByRole("button", { name: /^Unpin/ })
    .click();

  await sidePanel(page).getByText("This is no longer pinned.").waitFor();

  return faults;
}

async function refused(page: Page): Promise<string[]> {
  await naming(page);
  await page.keyboard.press("Enter");
  await row(page, NAME).waitFor();
  await naming(page);
  await field(page).fill("release  STEPS");
  await page.keyboard.press("Enter");
  await page.getByText("A note has that name.").waitFor();

  return is("what was typed stays", () => field(page).inputValue(), "release  STEPS");
}

const CASES: Case[] = [
  { name: "pinned, read and unpinned", look: WIDE, play: pinned },
  { name: "a name in use", look: WIDE, play: refused },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
