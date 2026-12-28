import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { ANSWER, settle } from "../support/acting";
import { playAll } from "../support/cases";

const PARTS = "Your own answer to: Which parts should it show?";
const OWN = "a clock, half typ";

async function keepsAnswers(page: Page): Promise<string[]> {
  const columns = page.getByRole("radio", { name: "Columns", exact: true });
  const tabs = page.getByRole("checkbox", { name: "Tabs", exact: true });
  const field = page.getByRole("textbox", { name: ANSWER });

  await say(page, "questions");
  await columns.click();
  await tabs.click();
  await page.getByRole("textbox", { name: PARTS }).fill(OWN);
  await settle(page);
  await page.reload();
  await field.waitFor();

  const faults: string[] = [];

  if ((await field.getAttribute("aria-label")) !== PARTS) {
    faults.push(...((await columns.isChecked()) ? [] : ["the first answer is lost"]));
    await page.getByRole("button", { name: "Next question", exact: true }).click();
    await tabs.waitFor();
  }

  faults.push(...((await tabs.isChecked()) ? [] : ["the ticked choice is lost"]));

  const kept = await field.inputValue();

  faults.push(...(kept === OWN ? [] : [`the own answer is ${JSON.stringify(kept)}`]));
  await page.getByRole("button", { name: "Submit", exact: true }).click();
  await page.getByText("The layout is Columns, with: Tabs, a clock").waitFor();

  return faults;
}

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, [{ name: "during two questions", play: keepsAnswers }]);
}
