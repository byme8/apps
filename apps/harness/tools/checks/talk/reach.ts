import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { settle } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { namesOf } from "../support/words/reading";

type Reach = { message: string; press?: string[]; wanted: (string | RegExp)[]; tree: string[] };

const MOST_TABS = 40;
const FADE_MS = 250;
const RUN = /^Read 1 file, changed 3 files/;

const REACHED: Record<string, Reach> = {
  "two permissions": {
    message: "permissions",
    wanted: [
      "Message",
      "Stop",
      /^Permission: Allow this change\?/,
      "Next request",
      "Yes",
      "Yes, and allow all edits during this session",
      "No",
      /^Edit src\/list\/scroll\.rs/,
      /^git log/,
      "Fake agent is waiting for your permission",
    ],
    tree: ['- group "Permission', '- button "Yes"', '- button "Next request"'],
  },
  "a question": {
    message: "questions",
    wanted: [/^Your own answer to/, /^Layout: /, "Decline", "Columns", "Stop"],
    tree: ['- group "Layout', '- radiogroup "Which layout', '- radio "Columns"'],
  },
  "a run and an open row": {
    message: "tools",
    press: [RUN.source, "^ls src/list"],
    wanted: ["Message", RUN, /^ls src\/list/, /^Read src\/list\/none\.rs/, "Copy the response"],
    tree: ['- button "Read 1 file, changed 3 files', '- button "ls src/list'],
  },
  "a problem": { message: "crash", wanted: ["Message", "Retry"], tree: ["- alert"] },
};

function lookOf(focused: Element): string {
  const looks: string[] = [];

  for (let at: Element | null = focused; at && looks.length < 4; at = at.parentElement) {
    const { outlineStyle, outlineColor, outlineWidth, boxShadow, borderColor } =
      getComputedStyle(at);

    const outline = outlineStyle === "none" ? "" : `${outlineColor} ${outlineWidth}`;

    looks.push([outline, boxShadow, borderColor].join(" "));
  }

  return looks.join(" / ");
}

async function hasRing(page: Page): Promise<boolean> {
  const focused = await page.locator("*:focus").last().elementHandle();

  if (!focused || (await focused.evaluate((element) => element.matches("textarea, input")))) {
    return focused !== null;
  }

  await page.waitForTimeout(FADE_MS);

  const withFocus = await focused.evaluate(lookOf);

  await focused.evaluate((element) => (element as HTMLElement).blur());
  await page.waitForTimeout(FADE_MS);

  const without = await focused.evaluate(lookOf);

  await focused.evaluate((element) => (element as HTMLElement).focus());

  return withFocus !== without;
}

function isOnlyScrolled(focused: Element): boolean {
  return (focused as HTMLElement).tabIndex < 0;
}

export async function walked(page: Page): Promise<{ names: string[]; faults: string[] }> {
  const names: string[] = [];
  const faults: string[] = [];

  for (let pressed = 0; pressed < MOST_TABS; pressed += 1) {
    await page.keyboard.press("Tab");

    const focused = page.locator("*:focus");

    if ((await focused.count()) === 0 || (await focused.last().evaluate(isOnlyScrolled))) {
      continue;
    }

    const { role, name } = await namesOf(focused.last());

    if (names.includes(name)) {
      continue;
    }

    names.push(name);
    faults.push(...(name === "" ? [`a ${role} without a name takes the focus`] : []));
    faults.push(...((await hasRing(page)) ? [] : [`"${name}" shows no ring`]));
  }

  return { names, faults };
}

async function reaches(page: Page, reach: Reach): Promise<string[]> {
  await say(page, reach.message);

  for (const name of reach.press ?? []) {
    await page
      .getByRole("button", { name: new RegExp(name) })
      .first()
      .click();
  }

  await settle(page);

  const { names, faults } = await walked(page);
  const tree = await page.locator("main").ariaSnapshot();

  const missed = reach.wanted.filter((wanted) => {
    return !names.some((name) =>
      typeof wanted === "string" ? name === wanted : wanted.test(name),
    );
  });

  const unnamed = reach.tree.filter((line) => !tree.replaceAll("'", "").includes(line));

  return [
    ...missed.map((name) => `Tab does not reach ${String(name)}`),
    ...unnamed.map((line) => `the tree of names lacks ${line}`),
    ...faults,
  ];
}

export function check(browser: Browser): Promise<string[]> {
  const cases: Case[] = Object.entries(REACHED).map(([name, reach]) => ({
    name,
    play: (page) => reaches(page, reach),
  }));

  return playAll(browser, cases);
}
