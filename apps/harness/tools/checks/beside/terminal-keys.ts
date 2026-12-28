import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import type { App } from "../app";
import { settle, untilFocused } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import {
  enter,
  openShell,
  PROMPT,
  rowsOf,
  screenOf,
  untilInShell,
  untilRunning,
  untilShown,
} from "../support/terminal/shell";
import { KEYS } from "../support/terminal/keys";
import { rowNames, same } from "../support/threads";

const RAW = "stty -icanon -echo -isig -ixon -iexten -icrnl -inlcr";
const COPIES = ["Meta+c", "Control+Shift+c", "Control+Insert", "Control+c"];
const PASTES = ["Control+v", "Control+Shift+v", "Shift+Insert"];
const QUERIES = String.raw`\033[c\033[>c\033[5n\033[6n\033[?6n`;
const ANSWERS = /^\^\[\[\?6c\^\[\[>0;\d+;1c\^\[\[0n\^\[\[1;1R(\^\[\[\?1;1R)?$/;
const ROW_MIDDLE = 9;

function joined(shown: string): string {
  return shown.replaceAll("\n", "");
}

async function readsRaw(page: Page, before = ""): Promise<void> {
  await enter(page, `clear; ${before}${RAW}; echo ready; cat -vt`);
  await untilShown(page, /^ready\n/);
}

async function sentBy(page: Page, key: string, number: number): Promise<string> {
  const mark = `${number}`;

  await page.keyboard.type(`${mark}<`);
  await page.keyboard.press(key);
  await page.keyboard.type(`>${mark}`);

  const wanted = new RegExp(`${mark}<(.*)>${mark}`);

  for (let look = 0; look < 100; look += 1) {
    const [, sent] = wanted.exec(joined(await screenOf(page))) ?? [];

    if (sent !== undefined) {
      return sent;
    }

    await Bun.sleep(20);
  }

  return `(nothing came back, only ${joined(await screenOf(page)).slice(-80)})`;
}

async function sendsKeys(page: Page): Promise<string[]> {
  await openShell(page);
  await readsRaw(page);

  const faults: string[] = [];

  for (const [at, [key, wanted]] of KEYS.entries()) {
    faults.push(...same(key, await sentBy(page, key, 100 + at), wanted));
  }

  const rows = await rowNames(page);

  return [...faults, ...same("threads after every key", rows.length, 2)];
}

async function movesInProgram(page: Page): Promise<string[]> {
  await openShell(page);
  await readsRaw(page, String.raw`printf '\033[?1h'; `);

  return [
    ...same("ArrowUp", await sentBy(page, "ArrowUp", 100), "^[OA"),
    ...same("Home", await sentBy(page, "Home", 101), "^[OH"),
    ...same("Shift+ArrowUp", await sentBy(page, "Shift+ArrowUp", 102), "^[[1;2A"),
  ];
}

async function answersOnce(page: Page): Promise<string[]> {
  await openShell(page);
  await enter(page, `clear; ${RAW}; printf '${QUERIES}'; cat -vt`);
  await untilShown(page, "R");
  await settle(page);

  const said = joined(await screenOf(page)).trim();

  return ANSWERS.test(said) ? [] : [`the answers are ${JSON.stringify(said)}`];
}

async function pointAt(page: Page, row: number): Promise<{ x: number; y: number }> {
  const { x = 0, y = 0 } = (await rowsOf(page).nth(row).boundingBox()) ?? {};

  return { x, y: y + ROW_MIDDLE };
}

async function copies(page: Page, app: App): Promise<string[]> {
  await openShell(page);
  await enter(page, "clear; printf 'alpha-beta gamma/delta\\nsecond line\\n'");
  await untilShown(page, /^alpha-beta gamma\/delta\nsecond line\n%/);

  const faults: string[] = [];
  const { x, y } = await pointAt(page, 0);
  const copied = (key: string) => page.keyboard.press(key).then(() => app.hear("copy", 3_000));

  for (const key of COPIES) {
    await page.mouse.dblclick(x + 20, y);
    faults.push(...same(`two clicks and ${key}`, await copied(key), "alpha-beta"));
    await page.waitForTimeout(600);
  }

  await page.mouse.click(x + 20, y, { clickCount: 3 });
  faults.push(...same("three clicks", await copied("Meta+c"), "alpha-beta gamma/delta"));

  const { x: left, y: below } = await pointAt(page, 1);

  await page.mouse.move(x + 1, y);
  await page.mouse.down();
  await page.mouse.move(left + 48, below, { steps: 6 });
  await page.mouse.up();
  await page.keyboard.press("Meta+c");
  faults.push(...same("a drag", await app.hear("copy alpha-beta gamma/delta", 3_000), ""));
  await enter(page, "sleep 98171");
  await untilRunning("98171", 1);
  await page.keyboard.press("Control+c");
  await untilShown(page, /\^C\n%/);

  return faults;
}

async function paste(page: Page, app: App, text: string): Promise<void> {
  await app.heard("paste");

  await page.evaluate((words) => {
    const clipboardData = new DataTransfer();

    clipboardData.setData("text/plain", words);

    document.activeElement?.dispatchEvent(
      new ClipboardEvent("paste", { clipboardData, bubbles: true, cancelable: true }),
    );
  }, text);
}

async function pastes(page: Page, app: App): Promise<string[]> {
  await openShell(page);

  for (const [at, key] of PASTES.entries()) {
    await page.keyboard.press(key);
    await paste(page, app, `echo pasted-${at}`);
    await page.keyboard.press("Enter");
    await untilShown(page, new RegExp(`\npasted-${at}\n`));
  }

  await untilShown(page, PROMPT);
  await readsRaw(page, String.raw`printf '\033[?2004h'; `);
  await page.keyboard.press("Control+v");
  await paste(page, app, "in");

  const bracketed = await untilShown(page, "[201~");

  return same("a bracketed paste", bracketed.includes("^[[200~in^[[201~"), true);
}

async function leavesToApp(page: Page): Promise<string[]> {
  await openShell(page);
  await page.keyboard.press("Control+b");
  await page.keyboard.press("Control+n");
  await page.keyboard.press("Control+Tab");
  await untilFocused(page, "Terminal");
  await page.keyboard.press("Escape");
  await page.keyboard.press("Tab");
  await untilFocused(page, "Terminal");

  const { length } = await rowNames(page);

  await page.keyboard.press("Meta+b");
  await page.waitForFunction(() => document.activeElement?.closest("[data-sidebar]"));
  await page.locator("[data-shell]").click();
  await untilInShell(page);

  return same("rows of the list", length, 2);
}

export function check(browser: Browser): Promise<string[]> {
  const cases: Case[] = [
    { name: "every key", play: sendsKeys },
    { name: "the keys of a program", play: movesInProgram },
    { name: "queries", play: answersOnce },
    { name: "copying", play: copies },
    { name: "pasting", play: pastes },
    { name: "keys of the app", play: leavesToApp },
  ];

  return playAll(browser, cases);
}
