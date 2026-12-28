import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { rowOf } from "../support/acting";
import { type Case, playAll } from "../support/cases";

type Stopped = { message: string; asked: string[]; choice: string };

const DRAFT = "kept while it stops";

const STOPPED: Stopped[] = [
  { message: "edit", asked: ["Edit src/list/scroll.rs"], choice: "Yes" },
  {
    message: "permissions",
    asked: ["Edit src/list/scroll.rs", "git log --oneline"],
    choice: "Yes",
  },
  { message: "question", asked: ["Question: Width"], choice: "Decline" },
];

async function stops(page: Page, { message, asked, choice }: Stopped): Promise<string[]> {
  const button = (name: string) => page.getByRole("button", { name, exact: true });
  const field = page.getByRole("textbox", { name: "Message", exact: true });
  const isMessageShown = choice === "Yes";

  await say(page, message);
  await button(choice).first().waitFor();

  if (isMessageShown) {
    await field.fill(DRAFT);
  }

  await button("Stop").click();
  await button("Send").waitFor();
  await button(choice).first().waitFor({ state: "hidden" });

  const kept = await field.inputValue();
  const faults: string[] = [];

  if (kept !== (isMessageShown ? DRAFT : "")) {
    faults.push(`the message box holds ${JSON.stringify(kept)}`);
  }

  if ((await page.getByText(/is waiting for your permission|has a question/).count()) > 0) {
    faults.push("the line under the message still asks");
  }

  for (const title of asked) {
    const words = await rowOf(page, title).innerText();

    if (!words.includes("Cancelled")) {
      faults.push(`the row says ${JSON.stringify(words.replaceAll(/\s+/g, " "))}`);
    }
  }

  await page.getByText("Stopped", { exact: true }).waitFor();

  return faults;
}

export function check(browser: Browser): Promise<string[]> {
  const cases: Case[] = STOPPED.map((one) => ({
    name: `Stop during "${one.message}"`,
    play: (page) => stops(page, one),
  }));

  return playAll(browser, cases);
}
