import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import type { Change } from "../../../web/src/link/types";
import { PLACED } from "../../../web/test/fixtures";
import { box, ONE, OTHERS, QUEUE } from "../../../web/test/fixtures/message-box";
import { focusedIn, tabTo } from "../support/acting";
import { showAgent } from "../support/around";
import { namesOf } from "../support/words/reading";
import { hasFocus, playStubs, type Stage, type StubCase } from "../support/stubbed";

const SMALLEST = { width: 480, height: 360 };
const BUSY = { canSend: true, isBusy: true, goes: "queue", sendMode: "queue" } as const;
const STEERS = { ...QUEUE, hasSteering: true, canSteer: true };
const LONG = "a long first message ".repeat(60);
const OPTIONS: Change = { kind: "options", options: { ...ONE, others: OTHERS } };

const COMMANDS: Change = {
  kind: "commands",
  commands: Array.from({ length: 12 }, (_, at) => {
    return { name: `command-${at}`, description: "What it does ".repeat(9), hint: null };
  }),
};

function whyHidden(element: Element): string {
  const { left, top, right, bottom } = element.getBoundingClientRect();
  const hit = document.elementFromPoint((left + right) / 2, (top + bottom) / 2);
  const isInside = left >= 0 && top >= 0 && right <= innerWidth && bottom <= innerHeight;

  if (!isInside) {
    return `lies at ${[left, top, right, bottom].map(Math.round).join(", ")}`;
  }

  return element.contains(hit) || hit?.contains(element) ? "" : "is covered";
}

async function reached({ is }: Stage, control: Locator): Promise<void> {
  const { name } = await namesOf(control);

  await is(`"${name}"`, () => control.evaluate(whyHidden), "");
}

function isWide(page: Page): Promise<boolean> {
  return page.evaluate(() => document.documentElement.scrollWidth > innerWidth);
}

async function sends(stage: Stage): Promise<void> {
  const { page, field, button, heard, is } = stage;

  await field.click();
  await page.keyboard.type(LONG);
  await reached(stage, field);
  await reached(stage, button("Send"));
  await reached(stage, button(/^Options/));
  await button("Send").click();
  await is("sent", () => heard().some(({ kind }) => kind === "send"), true);
  await is("sideways", () => isWide(page), false);
}

async function working(stage: Stage): Promise<void> {
  const { page, field, button, is } = stage;

  await field.click();
  await page.keyboard.type("more");

  for (const name of ["Queue", "Stop", "Steer waiting message 1 now", "Edit waiting message 1"]) {
    await reached(stage, button(name));
  }

  await button(/^Choose what/).click();

  for (const item of await page.getByRole("menuitemradio").all()) {
    await reached(stage, item);
  }

  await page.keyboard.press("Escape");
  await is("sideways", () => isWide(page), false);
}

async function picks(stage: Stage): Promise<void> {
  const { page, button, field, acts, is } = stage;
  const picker = page.getByRole("dialog", { name: "Options" });

  await button(/^Options/).click();
  await reached(stage, picker);
  await reached(stage, page.getByRole("textbox", { name: "Search models" }));
  await reached(stage, page.getByRole("radio", { name: "Fast" }));
  await button("Permission mode: Ask").click();
  await page.getByRole("menuitemradio", { name: /^Allow all/ }).click();
  await showAgent(picker, "Other agent");
  await page.getByRole("option", { name: "Third" }).click();
  await is("told", () => acts().map(({ kind }) => kind), ["setOption", "pickAgent"]);
  await page.keyboard.press("Escape");
  await is("the focus", hasFocus(field), true);
  await field.click();
  await page.keyboard.type("/");
  await page.getByRole("option").nth(11).click();
  await is("the lists fit", () => isWide(page), false);
}

const IN_PICKER = [
  'textbox "Search models"',
  'listbox "Provider"',
  'listbox "Model"',
  'listbox "Effort"',
  'option "Fake agent"',
  'option "Small"',
  'radiogroup "Fast"',
  'button "Permission mode: Ask"',
];

async function tabbed(stage: Stage): Promise<void> {
  const { page, field, is } = stage;

  await field.click();
  await page.keyboard.type("more");
  await page.keyboard.press("Tab");

  const order = [/^Options: Large Medium$/, /^Queue$/, /^Choose what Enter does/, /^Stop$/];

  for (const name of order) {
    await tabTo(page, name);
  }

  const back = [
    "Remove waiting message 2",
    "Edit waiting message 2",
    "Steer waiting message 2 now",
  ];

  for (const name of back) {
    await tabTo(page, name, "Shift+Tab");
  }

  await tabTo(page, /^Options/);
  await page.keyboard.press("Enter");
  await is("the picker by key", () => focusedIn(page), "Search models");

  const tree = await page.getByRole("dialog", { name: "Options" }).ariaSnapshot();

  await is("names left out", () => IN_PICKER.filter((name) => !tree.includes(name)), []);
}

async function drafts(stage: Stage): Promise<void> {
  const { page, button, field, is } = stage;

  await reached(stage, button("Folder: site"));
  await reached(stage, field);
  await reached(stage, button("Send"));
  await button("Folder: site").click();

  for (const item of await page.getByRole("option").all()) {
    await item.scrollIntoViewIfNeeded();
    await reached(stage, item);
  }

  await is("sideways", () => isWide(page), false);
}

const DRAFT: Change[] = [
  { kind: "order", keys: [] },
  {
    kind: "folders",
    folders: ["site", "nobs", "tools"].map((name) => {
      return { path: `/work/${name}`, name, isChosen: false, isRemovable: true, symbolsFrom: null };
    }),
  },
  {
    kind: "head",
    head: {
      thread: 1,
      title: "New thread",
      folder: "site",
      path: "/work/site",
      isDraft: true,
      hasSession: false,
      asksBeforeRemoval: false,
      unknownAgent: null,
      placed: PLACED,
      place: null,
    },
  },
];

const AT_REST = [box({ canSend: true }), OPTIONS, COMMANDS];
const AT_WORK = [box({ ...BUSY, queue: STEERS }), OPTIONS];

const CASES: StubCase[] = [
  { name: "a long message", changes: AT_REST, play: sends },
  { name: "queue", changes: AT_WORK, play: working },
  { name: "pickers", changes: AT_REST, play: picks },
  { name: "reach", changes: AT_WORK, play: tabbed },
  { name: "draft", changes: [...AT_REST, ...DRAFT], play: drafts },
].map((one) => ({ ...one, look: SMALLEST }));

export function check(browser: Browser): Promise<string[]> {
  return playStubs(browser, CASES);
}
