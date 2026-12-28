import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { focusedIn, settle, tabTo, untilFocused } from "../support/acting";
import { allOf, checkedOnDesk, type OnDesk } from "../support/console/desk";
import {
  ask,
  button,
  type Desk,
  endAs,
  field,
  openForm,
  play,
  REPLY_FIELD,
  says,
  SMALLEST,
  start,
  use,
} from "../support/console/moves";
import { walk } from "../support/reach/walk";
import { same } from "../support/threads";

const CRASHED = "The session has crashed. Press Retry in Harness";
const SEND_FIRST = "Send a message in Harness first";
const PLAYING = "A scenario is playing. Press Stop playing first";
const NOTHING_DONE = "Nothing was done by hand since the last message";
const PAUSE = "Pause after this many steps";
const OTHER_ENDS = "Other ways to end";

const SCROLLED_MS = 100;
const STEPPERS = [/^(De|In)crease$/];

const WANTED = [
  PAUSE,
  "Think",
  "Plan",
  "Change its source",
  "File",
  "Text before",
  "Text after",
  "Ask for permission first",
  "Close",
  "Ask for permission",
  "Take back",
  "Output",
  "Failed",
  "Done",
  "Save as scenario",
  REPLY_FIELD,
  "End turn",
  OTHER_ENDS,
];

function reasonOf(page: Page): Locator {
  return page.locator('[data-slot="reason-popup"][data-open]');
}

function outOfRoom(control: Element): string {
  const place = control.getBoundingClientRect();
  const room = control.closest("[data-page]")?.getBoundingClientRect();
  const { top, bottom } = room ?? { top: 0, bottom: innerHeight };
  const isHigher = place.height > bottom - top;

  const isIn = place.top >= top - 1 && (isHigher || place.bottom <= bottom + 1);

  return isIn ? "" : [place.top, place.bottom, top, bottom].map(Math.round).join(", ");
}

async function inView(focused: Locator, name: string): Promise<string[]> {
  await focused.page().waitForTimeout(SCROLLED_MS);

  const where = await focused.evaluate(outOfRoom);

  return where === "" ? [] : [`"${name}" has the focus out of view: ${where}`];
}

const everyControl: OnDesk<string[]> = async (desk) => {
  const { console } = desk;

  await ask(desk);
  await start(console, "Search");
  await use(console, "Command", "Ask for permission");
  await openForm(console, "Edit");

  const { reached, faults } = await walk(console, { visit: inView, spared: STEPPERS });
  const missed = WANTED.filter((name) => !reached.includes(name));

  return [...missed.map((name) => `Tab does not stop on ${name}`), ...faults];
};

const wayBack: OnDesk<string[]> = async (desk) => {
  const { console } = desk;

  await ask(desk);
  await tabTo(console, "Read");
  await console.keyboard.press("Enter");
  await untilFocused(console, "File");
  await console.keyboard.press("Escape");
  await untilFocused(console, "Read");
  await tabTo(console, REPLY_FIELD);
  await tabTo(console, OTHER_ENDS);
  await console.keyboard.press("Enter");
  await console.getByRole("menu").waitFor();
  await console.keyboard.press("Escape");
  await untilFocused(console, OTHER_ENDS);
  await console.keyboard.press("Enter");
  await console.getByRole("menu").waitFor();
  await untilFocused(console, "Token limit");
  await console.keyboard.press("End");
  await console.keyboard.press("ArrowUp");
  await console.keyboard.press("Enter");
  await says(console, `${CRASHED}.`);

  return [];
};

type Asked = { name: string; wanted: string; key?: string };

async function why(console: Page, { name, wanted, key = "Tab" }: Asked): Promise<string[]> {
  await tabTo(console, name, key);
  await reasonOf(console).filter({ hasText: wanted }).waitFor();

  const shown = await reasonOf(console).innerText();
  const heard = await console.locator("*:focus").getAttribute("aria-description");

  return [
    ...same(`the reason of ${name}`, shown, wanted),
    ...same(`what is heard of ${name}`, heard, wanted),
  ];
}

const reasons: OnDesk<string[]> = async (desk) => {
  const { console } = desk;

  const early = [
    ...(await why(console, { name: "Save as scenario", wanted: NOTHING_DONE })),
    ...(await why(console, { name: "End turn", wanted: SEND_FIRST })),
  ];

  await play(console, "Threads", "steps");
  await button(console, "Stop playing").waitFor();

  const playing = await why(console, { name: "Play commands", wanted: PLAYING });

  await button(console, "Stop playing").click();
  await endAs(desk, "Crash");
  await says(console, `${CRASHED}.`);

  const crashed = await why(console, { name: "End turn", wanted: CRASHED, key: "Shift+Tab" });

  await console.keyboard.press("Enter");
  await settle(console);

  return [
    ...early,
    ...playing,
    ...crashed,
    ...same("the focus after Enter on a button that is off", await focusedIn(console), "End turn"),
  ];
};

const copiesReason: OnDesk<string[]> = async ({ console }: Desk) => {
  const place = await button(console, "End turn").boundingBox();

  await console.mouse.move((place?.x ?? 0) + 20, (place?.y ?? 0) + 10);
  await reasonOf(console).waitFor();

  const text = await reasonOf(console).boundingBox();
  const middle = (text?.y ?? 0) + (text?.height ?? 0) / 2;
  const left = (text?.x ?? 0) + 3;

  await console.mouse.move(left, middle, { steps: 8 });
  await console.mouse.down();
  await console.mouse.move(left + (text?.width ?? 0) - 6, middle, { steps: 6 });
  await console.mouse.up();

  const picked = await console.evaluate(() => getSelection()?.toString() ?? "");

  return same("the reason that is selected", picked, SEND_FIRST);
};

const pressed: OnDesk<string[]> = async (desk) => {
  const { console } = desk;
  const faults: string[] = [];

  await ask(desk);

  for (const name of [/^Replies, /, "Slow", "End turn"]) {
    await field(console, REPLY_FIELD).focus();
    await console.getByRole("button", { name }).first().click();
    await settle(console);
    faults.push(...same(`the focus after ${String(name)}`, await focusedIn(console), REPLY_FIELD));
  }

  await console.keyboard.press("ControlOrMeta+w");
  await desk.app.heard("close console");

  return faults;
};

export function check(browser: Browser): Promise<string[]> {
  const isEngineOfApp = browser.browserType().name() === "webkit";

  return allOf({
    "every control in the smallest window": checkedOnDesk(
      { browser, look: SMALLEST },
      everyControl,
    ),
    "the way back": checkedOnDesk({ browser }, wayBack),
    "why a control is off": checkedOnDesk({ browser }, reasons),
    ...(isEngineOfApp ? { "copying a reason": checkedOnDesk({ browser }, copiesReason) } : {}),
    "a click": checkedOnDesk({ browser }, pressed),
  });
}
