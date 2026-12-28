import type { Browser, Locator, Page } from "../../../../web/node_modules/@playwright/test";
import type { App, Look, Opened } from "../../app";
import { openPage, say } from "../../app";
import { settle, untilFocused } from "../acting";

export type Desk = { console: Page; main: Page };

export const REPLY_FIELD = "Reply as the agent";
export const MESSAGE = "Why does the list jump?";
export const REPLIED = "The heights are kept too long.";
export const AS_IT_OPENS = { width: 460, height: 720 };
export const SMALLEST = { width: 400, height: 360 };
export const YOUR_TURN = "Your turn: you are the agent.";

const START = "open console ";

export function button(page: Page, name: string): Locator {
  return page.getByRole("button", { name, exact: true });
}

export function field(page: Page, name: string): Locator {
  return page.getByRole("textbox", { name, exact: true });
}

export async function openConsole(browser: Browser, app: App, look: Look = {}): Promise<Opened> {
  const address = (await app.heard(START)).slice(START.length);
  const opened = await openPage(browser, { address }, { ...AS_IT_OPENS, ...look });

  await opened.page.getByRole("heading", { name: "Act as the agent" }).waitFor();
  await opened.page.getByText("Harness is starting.").waitFor({ state: "hidden" });

  return opened;
}

export async function says(console: Page, line: string): Promise<void> {
  await console.getByText(line, { exact: true }).last().waitFor();
}

export async function ask({ console, main }: Desk, message = MESSAGE): Promise<void> {
  await say(main, message);
  await says(console, YOUR_TURN);
}

export async function reply({ console, main }: Desk): Promise<void> {
  await untilFocused(console, REPLY_FIELD);
  await console.keyboard.type("The heights are kept **too long**.");
  await console.keyboard.press("Enter");
  await main.locator('[data-entry][data-kind="text"]').getByText(REPLIED).last().waitFor();
}

export async function openForm(console: Page, kind: string): Promise<Locator> {
  await button(console, kind).first().click();
  await console.locator("[data-form]").waitFor();

  return console.locator("[data-form]");
}

export async function use(console: Page, kind: string, go: string): Promise<void> {
  const form = await openForm(console, kind);

  await form.getByRole("button", { name: go, exact: true }).click();
  await form.waitFor({ state: "detached" });
}

export async function start(console: Page, kind: string): Promise<void> {
  const form = await openForm(console, kind);

  await form.getByRole("button", { name: "Later", exact: true }).click();
  await form.getByRole("button", { name: "Start", exact: true }).click();
  await form.waitFor({ state: "detached" });
  await console.getByRole("heading", { name: "Running" }).waitFor();
}

export async function endAs({ console }: Desk, name: string): Promise<void> {
  await button(console, "Other ways to end").click();
  await console.getByRole("menuitem", { name, exact: true }).click();
}

export async function play(console: Page, group: string, name: string): Promise<void> {
  const fold = console.getByRole("button", { name: new RegExp(`^${group}, \\d+$`) });

  if ((await fold.getAttribute("aria-expanded")) === "false") {
    await fold.click();
  }

  await button(console, `Play ${name}`).click();
}

export async function textOf(page: Page): Promise<string> {
  await settle(page);

  return page.evaluate(() => {
    const fields = [...document.querySelectorAll<HTMLInputElement>("textarea, input")];

    const written = fields.map((field) => {
      return [field.ariaLabel ?? "", field.placeholder, field.value].join("\n");
    });

    return [document.body.innerText, ...written].join("\n");
  });
}
