import { mkdirSync, writeFileSync } from "node:fs";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { type App, type Room, say, untilIdle } from "../app";
import { settle } from "../support/acting";
import { is, openOptions, sentTo } from "../support/around";
import { type Case, playAll } from "../support/cases";
import { inRoom, messageOf, newThread, openThread, withPage } from "../support/threads";
import { pageOf } from "../support/windows";

const MANY = 50_001;
const PER_FOLDER = 500;
const CAPPED = "Only the first 50,000 files are listed";
const CYRILLIC = "звіт.txt";
const MODE = "Plan";
const SLOW = { env: { HARNESS_FAKE_OPEN_MS: "4000" } };

async function manyFiles({ folder }: Room): Promise<void> {
  for (let start = 0; start < MANY; start += PER_FOLDER) {
    const inside = join(folder, `part-${start}`);
    const count = Math.min(PER_FOLDER, MANY - start);

    await mkdir(inside);

    await Promise.all(
      Array.from({ length: count }, (_, at) => writeFile(join(inside, `${at}.txt`), "")),
    );
  }
}

function ignored({ folder, home }: Room): void {
  writeFileSync(join(home, ".zprofile"), `export PATH=${JSON.stringify(process.env.PATH)}\n`);
  Bun.spawnSync(["git", "init", "--quiet"], { cwd: folder });
  mkdirSync(join(folder, "target"));
  writeFileSync(join(folder, ".gitignore"), "target/\n");
  writeFileSync(join(folder, "target", "built.txt"), "");
  writeFileSync(join(folder, CYRILLIC), "");
}

function options(page: Page): Promise<string[]> {
  return page.getByRole("option").allInnerTexts();
}

async function capped(page: Page, { room }: App): Promise<string[]> {
  await manyFiles(room);
  await messageOf(page).pressSequentially("@");
  await page.getByText(CAPPED).waitFor({ timeout: 30_000 });

  return [];
}

async function files(page: Page, { room }: App): Promise<string[]> {
  await messageOf(page).pressSequentially("@built");
  await page.getByText("No files match").waitFor();
  await messageOf(page).fill("");
  await messageOf(page).pressSequentially("@зв");

  const found = async () => (await options(page)).join().includes(CYRILLIC);
  const faults = await is("found", found, true);

  await settle(page);
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await untilIdle(page, `You pointed me to: ${CYRILLIC} (found).`);

  return [...faults, ...(await is("sent", () => sentTo(room), [`@${CYRILLIC} `]))];
}

async function commands(page: Page, { room }: App): Promise<string[]> {
  await messageOf(page).pressSequentially("/");

  const faults = await is("before it runs", async () => (await options(page)).length > 0, true);

  await page.keyboard.press("Escape");
  await messageOf(page).fill("");
  await messageOf(page).pressSequentially("/nobody knows");
  await page.keyboard.press("Enter");
  await untilIdle(page, "I do not know /nobody.");

  return [...faults, ...(await is("sent as typed", () => sentTo(room), ["/nobody knows"]))];
}

function control(page: Page): Promise<string | null> {
  return page.getByRole("button", { name: /^Options: / }).getAttribute("aria-label");
}

async function picks(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    const first = await withPage(browser, { room }, async (page) => {
      await messageOf(page).pressSequentially("a");
      await page.getByRole("button", { name: /^Options: Fake Large/ }).waitFor();

      const picker = await openOptions(page);

      await picker.getByRole("option", { name: "High" }).click();
      await page.keyboard.press("Escape");

      const faults = await is(
        "before the agent runs",
        () => control(page),
        "Options: Fake Large High",
      );

      await say(page, "think");
      await untilIdle(page, "I clear both in the same place");

      return [
        ...faults,
        ...(await is("the agent has it", () => control(page), "Options: Fake Large High")),
      ];
    });

    const second = await withPage(browser, { room, folder: null }, async (page) => {
      await say(page, "think");
      await untilIdle(page, "I clear both in the same place");

      return is("after a restart", () => control(page), "Options: Fake Large High");
    });

    return [...first, ...second];
  });
}

async function modeOf(page: Page): Promise<string> {
  const picker = await openOptions(page);

  const name = await picker
    .getByRole("button", { name: /: (Plan|Manual)$/ })
    .getAttribute("aria-label");

  await page.keyboard.press("Escape");

  return name ?? "";
}

async function defaultMode(page: Page, app: App): Promise<string[]> {
  await say(page, "think");
  await untilIdle(page, "I clear both in the same place");
  await page.keyboard.press("Meta+,");

  const browser = page.context().browser();
  const settings = browser ? await pageOf(browser, app, "settings") : undefined;

  if (!settings) {
    return ["no settings"];
  }

  await settings.page.getByRole("combobox", { name: /^Permission mode for Fake agent/ }).click();
  await settings.page.getByRole("option", { name: MODE }).click();
  await settle(page);
  await settings.close();
  await newThread(page);

  const faults = await is("a new thread", async () => (await modeOf(page)).endsWith(MODE), true);

  await openThread(page, "Think");

  return [
    ...faults,
    ...(await is("the one before", async () => (await modeOf(page)).endsWith("Manual"), true)),
  ];
}

async function whileItStarts(page: Page): Promise<string[]> {
  await say(page, "think");

  const line = page.getByText("Starting Fake agent");
  const faults = await is("the line under the box", () => line.count(), 1);

  await messageOf(page).fill("behind it");
  await page.keyboard.press("Enter");

  faults.push(
    ...(await is("more waits", () => page.getByRole("region", { name: "1 waiting" }).count(), 1)),
  );

  await page.keyboard.press("Meta+q");
  await page.getByRole("alertdialog").waitFor();
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: "Stop", exact: true }).click();

  return [
    ...faults,
    ...(await is("Stop gives it back", () => messageOf(page).inputValue(), "think")),
  ];
}

const CASES: Case[] = [
  { name: "more files than are listed", play: capped },
  { name: "files", start: { prepare: ignored, env: { SHELL: "/bin/zsh" } }, play: files },
  { name: "commands", play: commands },
  { name: "the default mode", play: defaultMode },
  { name: "while the agent starts", start: SLOW, play: whileItStarts },
];

export async function check(browser: Browser): Promise<string[]> {
  const played = await playAll(browser, CASES);
  const picked = await picks(browser);

  return [...played, ...picked.map((fault) => `a picked effort: ${fault}`)];
}
