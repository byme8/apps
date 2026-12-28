import type { Browser } from "../../../web/node_modules/@playwright/test";
import { ACTION_ENDED_MS, effects, expected, onStage, type Stage } from "../support/pages/stage";

const HEARD_MS = 700;
const BETWEEN_KEYS_MS = 200;
const MOST_SLIPPED = 1;
const LETTERS = "abcdefghij";

function stolen(said: string[]): string[] {
  return said.filter((line) => line.startsWith("stolen"));
}

async function forged({ page, intents, said, corner }: Stage): Promise<string[]> {
  const { x, y } = await corner(0);
  const asks = page.getByRole("textbox", { name: "Message" });
  const { x: left = 0, y: top = 0 } = (await asks.boundingBox()) ?? {};

  await page.waitForTimeout(ACTION_ENDED_MS);

  const alone = effects(intents());

  await page.mouse.click(left + 20, top + 10);
  await page.mouse.move(x + 100, y + 60, { steps: 5 });
  await page.keyboard.type(LETTERS, { delay: 120 });

  for (let turn = 0; turn < 8; turn += 1) {
    await page.mouse.wheel(0, 20);
    await page.waitForTimeout(150);
  }

  await page.keyboard.type(LETTERS, { delay: 60 });
  await page.waitForTimeout(HEARD_MS);

  return [
    ...expected("without the user", alone, []),
    ...expected("while the user types", effects(intents()).join(""), LETTERS + LETTERS),
    ...expected("keys that reached the page", stolen(said), []),
  ];
}

async function oneClick({ page, intents, said, corner }: Stage): Promise<string[]> {
  const { x, y } = await corner(0);
  const faults: string[] = [];

  for (const clicks of [1, 2]) {
    await page.mouse.click(x + 100, y + 60);
    await page.waitForTimeout(HEARD_MS);

    for (let turn = 0; turn < 5; turn += 1) {
      await page.mouse.wheel(0, 20);
      await page.waitForTimeout(150);
    }

    await page.waitForTimeout(ACTION_ENDED_MS);
    faults.push(...expected(`${clicks} clicks`, effects(intents()).length, clicks));
  }

  await page.keyboard.type(LETTERS, { delay: 60 });

  const isKept = stolen(said).length <= MOST_SLIPPED;

  return [...faults, ...expected("nearly all keys after an offer", isKept, true)];
}

async function oneKey({ page, intents, corner }: Stage): Promise<string[]> {
  const { x, y } = await corner(0);

  await page.mouse.click(x + 100, y + 60);
  await page.waitForTimeout(ACTION_ENDED_MS);

  return expected("a click that a page turns into keys", effects(intents()), ["walk"]);
}

async function usual({ page, intents, corner }: Stage): Promise<string[]> {
  const { x, y } = await corner(0);
  const spots = [10, 50, 80, 120, 160, 190, 220, 10];

  for (const spot of spots) {
    await page.mouse.click(x + 30, y + spot);
    await page.waitForTimeout(HEARD_MS);
  }

  await page.mouse.click(x + 100, y + 250);
  await page.keyboard.type("typed in the page");
  await page.keyboard.press("Enter");
  await page.waitForTimeout(HEARD_MS);

  return expected("real clicks and a key", effects(intents()), [
    "first",
    "https://example.com/a",
    "https://example.com/svg",
    "https://example.com/area",
    "first",
    "by a key",
  ]);
}

async function keys({ page, intents, corner }: Stage): Promise<string[]> {
  const { x, y } = await corner(0);

  await page.mouse.click(x + 100, y + 250);

  for (const key of ["1", "Meta+Backspace", "Meta+n", "Meta+Shift+s", "F2", "Meta+q"]) {
    await page.keyboard.press(key);
  }

  for (const key of ["Control+Tab", "Control+PageDown", "Control+PageUp"]) {
    await page.keyboard.press(key);
    await page.waitForTimeout(BETWEEN_KEYS_MS);
  }

  const walked = effects(intents());

  await page.keyboard.press("Escape");
  await page.waitForTimeout(100);
  await page.keyboard.type("back");
  await page.waitForTimeout(HEARD_MS);

  return [
    ...expected("keys in a page", walked, ["walk", "walk", "walk"]),
    ...expected("after Escape", effects(intents()).slice(3).join(""), "back"),
  ];
}

async function fromPageToPage({ page, intents, corner }: Stage): Promise<string[]> {
  const beggar = await corner(1);
  const { x, y } = await corner(0);

  await page.mouse.click(x + 100, y + 250);
  await page.keyboard.type("words", { delay: 100 });
  await page.waitForTimeout(HEARD_MS);

  const before = effects(intents());

  await page.mouse.click(beggar.x + 100, beggar.y + 60, { delay: 60 });
  await page.waitForTimeout(HEARD_MS);

  return [
    ...expected("another page than the one that is used", before, []),
    ...expected("a click from page to page", effects(intents()).length, 1),
  ];
}

async function byTab({ page, intents, corner }: Stage): Promise<string[]> {
  const { x, y } = await corner(0);

  await page.mouse.move(x + 100, y - 60);
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Shift+Tab");
  await page.waitForTimeout(HEARD_MS);

  return expected("Tab into a page that begs", effects(intents()), []);
}

const CASES: [string, string[], (stage: Stage) => Promise<string[]>][] = [
  ["forged", ["hostile"], forged],
  ["one click", ["beggar"], oneClick],
  ["forged keys", ["walker"], oneKey],
  ["real clicks", ["usual"], usual],
  ["keys", ["usual"], keys],
  ["two pages", ["usual", "beggar"], fromPageToPage],
  ["Tab", ["hostile"], byTab],
];

export async function check(browser: Browser): Promise<string[]> {
  const found = CASES.map(async ([name, pages, play]) => {
    const faults = await onStage(browser, pages, play);

    return faults.map((fault) => `${name}: ${fault}`);
  });

  return (await Promise.all(found)).flat();
}
