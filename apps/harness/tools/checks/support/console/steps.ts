import type { Page } from "../../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../../app";
import { settle, untilFocused } from "../acting";
import { newThread, openThread } from "../threads";
import {
  ask,
  button,
  type Desk,
  field,
  openForm,
  play,
  REPLY_FIELD,
  reply,
  says,
  start,
  use,
} from "./moves";

export const LOGIN = "Fix the login page";
export const ROWS = "Measure the rows of the list again";

const TABS_TO_PAUSE = 30;
const PAUSE = "Pause after this many steps";
const START = "Send a message in Harness, or play a scenario.";
const AGENT_SAYS = "I am a fake agent";

export async function twoThreads(main: Page): Promise<void> {
  await say(main, `${LOGIN}\nunknown`);
  await untilIdle(main, AGENT_SAYS);
  await newThread(main);
  await say(main, `${ROWS}\nunknown`);
  await untilIdle(main, AGENT_SAYS);
  await openThread(main, ROWS);
  await settle(main);
}

export async function goneThread(main: Page): Promise<void> {
  await say(main, `${LOGIN}\ngone`);
  await button(main, "Stop").waitFor({ state: "hidden" });
  await settle(main);
}

export async function searching(desk: Desk): Promise<void> {
  await ask(desk);
  await reply(desk);
  await start(desk.console, "Search");
}

export async function askToEdit(desk: Desk): Promise<void> {
  await ask(desk);
  await use(desk.console, "Edit", "Ask for permission");
  await desk.console.getByRole("heading", { name: "Running" }).waitFor();
}

export async function twoQuestions(desk: Desk): Promise<void> {
  await ask(desk);

  const form = await openForm(desk.console, "Question");

  await button(desk.console, "Add a question").click();
  await form.getByLabel("Question", { exact: true }).nth(1).waitFor();
  await form.evaluate((element) => element.scrollIntoView());
}

export async function playPaused({ console }: Desk): Promise<void> {
  await button(console, "Fast").click();
  await field(console, REPLY_FIELD).click();

  for (let pressed = 0; pressed < TABS_TO_PAUSE; pressed += 1) {
    if (await console.getByLabel(PAUSE).evaluate((at) => at === document.activeElement)) {
      break;
    }

    await console.keyboard.press("Tab");
  }

  await console.keyboard.type("2");
  await console.keyboard.press("Enter");
  await play(console, "Tools", "plan");
  await says(console, "Paused in plan.");
}

export async function saveWrongly(desk: Desk): Promise<void> {
  await ask(desk);
  await reply(desk);
  await button(desk.console, "Save as scenario").click();
  await untilFocused(desk.console, "Name");
  await desk.console.keyboard.type("my turn");
  await desk.console.keyboard.press("Enter");
  await desk.console.getByRole("alert").waitFor();
}

export async function endReplied(desk: Desk): Promise<void> {
  await ask(desk);
  await reply(desk);
  await button(desk.console, "End turn").click();
  await says(desk.console, START);
}

export async function endings({ console, main }: Desk): Promise<void> {
  await ask({ console, main });
  await button(console, "Other ways to end").click();
  await console.getByRole("menu").waitFor();
}
