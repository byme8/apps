import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { TOGETHER } from "../../../web/test/fixtures/together";
import {
  choose,
  differs,
  focusedName,
  type Played,
  playStubbed,
  rowsIn,
  SMALLEST,
  turn,
  twoGroups,
} from "../support/together/acting";
import type { Core } from "../support/together/core";

const MESSAGES = (TOGETHER.messages ?? []).filter(({ kind }) => kind === "picture");

async function rows(page: Page, core: Core): Promise<string[]> {
  const line = page.getByRole("button", { name: "Sent the notes of “Release”" });
  const notes = page.getByRole("document", { name: "Sent the notes of “Release”" });

  await line.focus();
  await page.keyboard.press("Enter");
  await notes.waitFor();

  const items = await notes.getByRole("listitem").count();
  const isOpen = await line.getAttribute("aria-expanded");

  await line.click();
  await turn(page);

  const left = await notes.count();
  const gone = await page.getByRole("button", { name: /Round the prices/ }).count();
  const width = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);

  await page.getByRole("button", { name: "Open the thread “Exporter”" }).click();
  await turn(page);

  return [
    ...differs("the notes", [items, isOpen, left], [2, "true", 0]),
    ...differs("a button for a thread that is gone", gone, 0),
    ...differs("too wide", width > 0, false),
    ...differs("opened", core.heard("open"), [{ kind: "open", thread: 2 }]),
  ];
}

async function parents(page: Page, core: Core): Promise<string[]> {
  await choose(page, "Icons", "Move under…");
  await page.getByRole("option").first().waitFor();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Escape");
  await turn(page);

  const [on] = (await focusedName(page)).split(",");
  const told = core.heard("decide").at(-1);
  const isOpen = await page.getByRole("option").count();

  return [
    ...differs("the answer", told && "choice" in told && told.choice, "cancel"),
    ...differs("the dialog", isOpen, 0),
    ...differs("the focus", on, "Icons"),
  ];
}

async function parentByMouse(page: Page): Promise<string[]> {
  await choose(page, "Icons", "Move under…");
  await page.getByRole("combobox").fill("zzz");
  await page.getByText("No threads found").waitFor();
  await page.keyboard.press("Enter");
  await page.getByRole("combobox").fill("");
  await page.getByRole("option", { name: "Fonts" }).click();

  return differs("the rows", (await rowsIn(page)).endsWith("1 shop | 2 Fonts | 3 Icons"), true);
}

const CASES: Played[] = [
  { name: "messages of agents", state: twoGroups(), more: MESSAGES, play: rows },
  {
    name: "messages in the smallest window",
    state: twoGroups(),
    more: MESSAGES,
    look: SMALLEST,
    play: rows,
  },
  { name: "leaving the parents", state: twoGroups(), play: parents },
  { name: "a parent by mouse", state: twoGroups(), play: parentByMouse },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubbed(browser, CASES);
}
