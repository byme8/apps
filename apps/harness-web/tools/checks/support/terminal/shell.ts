import type { Locator, Page } from "../../../../web/node_modules/@playwright/test";
import { until } from "../threads";

const LOOK_AGAIN_MS = 30;
const LONGEST_MS = 10_000;
const ROWS = "[data-shell] .xterm-rows";

export const PROMPT = /(^|\n)% *\s*$/;
export const KEY = "Control+`";

export function panelOf(page: Page): Locator {
  return page.locator('section[aria-label="Terminal"]');
}

export function buttonOf(page: Page): Locator {
  return page.getByRole("button", { name: "Terminal", exact: true });
}

export function rowsOf(page: Page): Locator {
  return page.locator(`${ROWS} > div`);
}

export async function screenOf(page: Page): Promise<string> {
  const rows = page.locator(ROWS);

  if ((await rows.count()) === 0) {
    return "";
  }

  return (await rows.innerText()).replaceAll("\u00a0", " ");
}

export async function untilShown(
  page: Page,
  words: string | RegExp,
  longest = LONGEST_MS,
): Promise<string> {
  const end = Date.now() + longest;
  let shown = "";

  while (Date.now() < end) {
    shown = await screenOf(page);

    if (typeof words === "string" ? shown.includes(words) : words.test(shown)) {
      return shown;
    }

    await Bun.sleep(LOOK_AGAIN_MS);
  }

  throw new Error(`the terminal never showed ${String(words)}, but ${shown.trim().slice(-300)}`);
}

export async function untilClosed(page: Page): Promise<void> {
  await panelOf(page).waitFor({ state: "detached" });
}

export async function untilInShell(page: Page): Promise<void> {
  await page.waitForFunction(() => document.activeElement?.matches("[data-shell] textarea"));
}

export async function openShell(page: Page, open = () => page.keyboard.press(KEY)): Promise<void> {
  await buttonOf(page).waitFor();
  await open();
  await untilInShell(page);
  await untilShown(page, "%");
}

export async function enter(page: Page, line: string): Promise<void> {
  await page.keyboard.type(line);
  await page.keyboard.press("Enter");
}

export async function firstLine(page: Page): Promise<string> {
  await page.locator("[data-shell]").hover();

  let last = "";

  for (let same = 0; same < 3;) {
    for (let turn = 0; turn < 40; turn += 1) {
      await page.mouse.wheel(0, -40_000);
    }

    await page.waitForTimeout(150);

    const [now = ""] = (await screenOf(page)).split("\n");

    same = now === last ? same + 1 : 0;
    last = now;
  }

  return last;
}

export function runningOf(tag: string): number[] {
  const found = Bun.spawnSync(["pgrep", "-f", `^sleep ${tag}`]).stdout.toString();

  return found.split("\n").filter(Boolean).map(Number);
}

export function untilRunning(tag: string, count: number): Promise<void> {
  return until(() => runningOf(tag).length === count, `${count} jobs ${tag}`);
}
