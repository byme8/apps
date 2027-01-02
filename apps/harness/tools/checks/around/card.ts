import { chmodSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { type App, type Room, say, untilIdle } from "../app";
import { panelOf, settle, untilFocused } from "../support/acting";
import { cardOf, is, overOf, SMALLEST, stackOf, thought, WIDE, cite } from "../support/around";
import { type Case, playAll } from "../support/cases";
import { inRoom, messageOf, newThread, openThread, withPage } from "../support/threads";

const KEY = "Meta+Shift+b";
const FILE = "list.txt";
const URL_OF = "https://github.com/example/list";
const THOUGHT = "I clear both in the same place";
const GIT = "Applications/Git.app/Contents/MacOS";

function git(folder: string, ...args: string[]): void {
  const who = ["-c", "user.name=Check", "-c", "user.email=check@example.com"];
  const { exitCode, stderr } = Bun.spawnSync(["git", ...who, ...args], { cwd: folder });

  if (exitCode !== 0) {
    throw new Error(`git ${args.join(" ")}: ${stderr.toString()}`);
  }
}

function makeRepository({ folder, home }: Room): void {
  writeFileSync(join(folder, FILE), "one\ntwo\n");
  git(folder, "init", "--quiet", "--initial-branch=main");
  git(folder, "add", FILE);
  git(folder, "commit", "--quiet", "--message", "First");
  git(folder, "remote", "add", "origin", "git@github.com:example/list.git");
  writeFileSync(join(folder, FILE), "one\nthree\nfour\n");
  writeFileSync(join(home, ".zprofile"), `export PATH=${JSON.stringify(process.env.PATH)}\n`);
  mkdirSync(join(home, GIT), { recursive: true });
  writeFileSync(join(home, GIT, "agit"), "");
  chmodSync(join(home, GIT, "agit"), 0o755);
}

async function repository(page: Page, { room, hear }: App): Promise<string[]> {
  const card = cardOf(page);
  const changes = card.getByRole("button", { name: /Show the changes in Git$/ });
  const label = (): Promise<string | null> => changes.getAttribute("aria-label");

  const faults = [
    ...(await is("the branch", () => card.getByText("main", { exact: true }).count(), 1)),
    ...(await is("the changes", label, "1 file changed, +2 -1. Show the changes in Git")),
  ];

  await changes.click();
  await hear("open changes");
  await card.getByRole("button", { name: "Open on GitHub" }).click();
  await hear(`open outside ${URL_OF}`);
  await card.getByRole("button", { name: /^Open the folder/ }).click();
  await hear(`open folder ${room.folder}`);
  writeFileSync(join(room.folder, "new.txt"), "one\n");
  await thought(page);

  return [
    ...faults,
    ...(await is(
      "read again after a turn",
      label,
      "2 files changed, +2 -1. Show the changes in Git",
    )),
  ];
}

async function context(page: Page): Promise<string[]> {
  const meter = page.getByRole("meter", { name: "Context" });
  const faults = await is("nothing before a reply", () => meter.count(), 0);

  await thought(page);

  const words = (text: string) => () => cardOf(page).getByText(text).count();

  faults.push(
    ...(await is("after the first reply", words("24k / 200k"), 1)),
    ...(await is("where it compacts", words("Auto-compacts at 167k"), 1)),
    ...(await is("what is left", words("142k left"), 1)),
  );

  await say(page, "unknown");
  await untilIdle(page, "I am a fake agent");

  return [...faults, ...(await is("after the next one", words("30k / 200k"), 1))];
}

async function compacted(page: Page): Promise<string[]> {
  await say(page, "compacting");
  await untilIdle(page, "I go on with the summary");

  const line = page.locator('[data-divider="compaction"]');

  const place = async (): Promise<string[]> => {
    const rows = await page.locator("[data-entry]").allInnerTexts();

    return rows.slice(-2).map((row) => row.trim().split("\n")[0] ?? "");
  };

  const panel = page.getByRole("complementary", { name: "Compacted context" });
  const opener = line.getByRole("button");
  const shown = () => panel.count();

  await opener.click();
  await panel.getByRole("heading", { name: "Right now" }).waitFor();
  await page.keyboard.press("Escape");

  const faults = await is("Escape closes", shown, 0);

  await opener.click();
  faults.push(...(await is("open again", shown, 1)));
  await opener.click();
  await settle(page);
  faults.push(...(await is("the line leaves it open", shown, 1)));
  await page.keyboard.press("Escape");

  return [
    ...faults,
    ...(await is("one line", () => line.count(), 1)),
    ...(await is("in its place", place, [
      "Context compacted automatically: 167,412 → 21,600 tokens",
      "I go on with the summary of what was said before.",
    ])),
    ...(await is("the meter", () => cardOf(page).getByText("27k / 200k").count(), 1)),
  ];
}

async function over(page: Page): Promise<string[]> {
  await thought(page);
  await cite(page, THOUGHT, "Why?");
  await messageOf(page).fill("a word");

  const faults = await is("closed at first", () => overOf(page).count(), 0);
  const button = page.getByRole("button", { name: "Thread details", exact: true });
  const beside = (page.viewportSize()?.width ?? 0) - 400;

  const ways: [string, () => Promise<void>][] = [
    ["Escape", () => page.keyboard.press("Escape")],
    ["a click beside it", () => page.mouse.click(beside, 200)],
    ["the button", () => button.click()],
    ["the key", () => page.keyboard.press(KEY)],
  ];

  for (const [way, close] of ways) {
    await page.keyboard.press(KEY);
    await overOf(page).waitFor();
    faults.push(...(await is(`the context before ${way}`, () => hasContext(page), true)));
    await close();
    faults.push(...(await is(way, () => overOf(page).count(), 0)));
    await untilFocused(page, "Message");
  }

  return [...faults, ...(await is("what is cited stays", () => stackOf(page).count(), 1))];
}

function hasContext(page: Page): Promise<boolean> {
  return overOf(page).getByText("24k / 200k").isVisible();
}

async function asked(page: Page): Promise<string[]> {
  await say(page, "permissions");
  await panelOf(page).waitFor();
  await page.keyboard.press(KEY);
  await overOf(page).waitFor();
  await page.setViewportSize(WIDE);

  const faults = await is("beside once there is room", () => cardOf(page).count(), 1);

  await page.setViewportSize(SMALLEST);

  return [
    ...faults,
    ...(await is("gone when it is narrow", () => overOf(page).count(), 0)),
    ...(await is(
      "the request can be answered",
      () => {
        return page.getByRole("button", { name: "Yes", exact: true }).isVisible();
      },
      true,
    )),
  ];
}

async function hidden(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    const first = await withPage(browser, { room, look: WIDE }, async (page) => {
      await thought(page);
      await page.keyboard.press(KEY);

      const faults = await is("the key hides it", () => cardOf(page).count(), 0);

      await newThread(page);
      faults.push(...(await is("in every thread", () => cardOf(page).count(), 0)));
      await openThread(page, "Think");

      return faults;
    });

    const again = { room, folder: null, look: WIDE };

    const second = await withPage(browser, again, async (page) => {
      const faults = await is("after a restart", () => cardOf(page).count(), 0);

      await page.getByRole("button", { name: "Thread details", exact: true }).click();

      return [...faults, ...(await is("the button shows it", () => cardOf(page).count(), 1))];
    });

    return [...first, ...second];
  });
}

const CASES: Case[] = [
  {
    name: "a repository",
    start: { prepare: makeRepository, env: { SHELL: "/bin/zsh" } },
    look: WIDE,
    play: repository,
  },
  { name: "context", look: WIDE, play: context },
  { name: "a compaction", look: WIDE, play: compacted },
  { name: "over at 900", look: { width: 900, height: 700 }, play: over },
  { name: "over at 639", look: { width: 639, height: 700 }, play: over },
  { name: "in the smallest window", look: SMALLEST, play: asked },
];

export async function check(browser: Browser): Promise<string[]> {
  const played = await playAll(browser, CASES);
  const kept = await hidden(browser);

  return [...played, ...kept.map((fault) => `hidden: ${fault}`)];
}
