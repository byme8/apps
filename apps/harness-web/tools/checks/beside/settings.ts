import { mkdirSync, symlinkSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import type { App } from "../app";
import { settle } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { choose, linesOf, openSettings, selectOf } from "../support/settings/page";
import {
  MODES,
  NEW_FOLDER,
  NO_RUNTIME,
  NOT_CHECKED,
  NOT_RUNNING,
  startsIn,
  TOLD,
  type Told,
} from "../support/settings/words";
import { inRoom, messageOf, newThread, openThread, same, withPage } from "../support/threads";

const MAIN = { ready: "main" };
const BARE = "/usr/bin:/bin";

type Play = (settings: Page, page: Page, app: App) => Promise<string[]>;

function inSettings(browser: Browser, play: Play) {
  return async (page: Page, app: App): Promise<string[]> => {
    const settings = await openSettings(page, app, browser);

    try {
      return [...(await play(settings.page, page, app)), ...settings.faults];
    } finally {
      await settings.close();
    }
  };
}

function tells({ threads, harnesses }: Told): Play {
  return async (settings) => {
    const [, , , ...command] = harnesses;
    const isLacking = command.includes("Copy");

    await settings.getByRole("button", { name: "Check again" }).waitFor();

    const [, , state] = await linesOf(settings, "Agent server");

    return [
      ...same("new threads", await linesOf(settings, "New threads"), threads),
      ...same("the server", state, "Running"),
      ...same("the harnesses", await linesOf(settings, "Harnesses"), harnesses),
      ...same("the hint", await settings.getByText(NEW_FOLDER).count(), isLacking ? 1 : 0),
    ];
  };
}

async function findsRuntime(browser: Browser): Promise<string[]> {
  return inRoom((room) => {
    const programs = join(room.root, "programs");
    const start = { room, env: { PATH: `${programs}:${BARE}` }, look: MAIN };

    const play = inSettings(browser, async (settings) => {
      const before = await linesOf(settings, "Agent server");
      const harnesses = await linesOf(settings, "Harnesses");
      const threads = await linesOf(settings, "New threads");

      mkdirSync(programs);
      symlinkSync(process.execPath, join(programs, "bun"));
      await settings.getByRole("button", { name: "Check again" }).click();
      await settings.getByText("Running", { exact: true }).waitFor();
      await selectOf(settings).waitFor();

      const [name, , , path] = await linesOf(settings, "Agent server");

      return [
        ...same("without a runtime", before, NO_RUNTIME),
        ...same("harnesses without a runtime", harnesses, NOT_CHECKED),
        ...same("new threads without a runtime", threads, NOT_RUNNING),
        ...same("the runtime", [name, path], ["Bun", join(programs, "bun")]),
        ...same("the hint", await settings.getByText(NEW_FOLDER).count(), 0),
      ];
    });

    return withPage(browser, start, play);
  });
}

async function describesModes(settings: Page): Promise<string[]> {
  const faults: string[] = [];

  await selectOf(settings).click();
  await settings.getByRole("option").first().waitFor();

  const offered = await settings.getByRole("option").allInnerTexts();

  await settings.getByRole("option", { name: "Auto", exact: true }).hover();
  await settings.getByText("Not on every model").waitFor();
  await settings.keyboard.press("Escape");

  for (const [mode, about] of MODES) {
    await choose(settings, mode);

    const [, , ...lines] = await linesOf(settings, "New threads");

    faults.push(...same(mode, lines, [...about, mode]));
  }

  const loud = settings.getByText(startsIn("this one and never asks"));
  const quiet = settings.getByText("Never asks.", { exact: true });
  const colorOf = (element: Element): string => getComputedStyle(element).color;
  const isMarked = (await loud.evaluate(colorOf)) !== (await quiet.evaluate(colorOf));

  return [
    ...faults,
    ...same("the modes", offered, ["Set by Fake agent", ...MODES.map(([mode]) => mode)]),
    ...same("the mode that never asks is marked", isMarked, true),
  ];
}

async function modeOf(page: Page): Promise<string> {
  await page.getByRole("button", { name: /^Options: / }).click();
  await page.getByRole("textbox", { name: "Search models" }).waitFor();

  const label = await page.getByRole("button", { name: /^Mode: / }).innerText();

  await page.keyboard.press("Escape");

  return label;
}

async function types(page: Page, text: string): Promise<void> {
  await messageOf(page).pressSequentially(text);
  await page.getByRole("button", { name: /^Options: Fake Large/ }).waitFor();
  await settle(page);
}

async function reachesDrafts(settings: Page, page: Page): Promise<string[]> {
  await types(page, "undecided");

  const before = await modeOf(page);

  await choose(settings, "Plan");
  await settle(page);

  const followed = await modeOf(page);
  const text = await messageOf(page).inputValue();

  await page.getByRole("button", { name: /^Options: / }).click();
  await page.getByRole("button", { name: /^Mode: / }).click();
  await page.getByRole("menuitemradio", { name: /^Accept edits/ }).click();
  await page.keyboard.press("Escape");
  await settle(page);
  await newThread(page);
  await types(page, "another");

  const fresh = await modeOf(page);

  await choose(settings, "Bypass permissions");
  await settle(page);

  const again = await modeOf(page);

  await openThread(page, "undecided");

  return [
    ...same("the mode before", before, "Manual"),
    ...same("the mode of an undecided draft", followed, "Plan"),
    ...same("its text", text, "undecided"),
    ...same("the mode of a new thread", fresh, "Plan"),
    ...same("the mode of it after another choice", again, "Bypass permissions"),
    ...same("the mode of a draft with its own", await modeOf(page), "Accept edits"),
  ];
}

export async function check(browser: Browser): Promise<string[]> {
  const cases: Case[] = [
    ...TOLD.map((told) => ({
      name: told.name,
      start: told.start,
      look: MAIN,
      play: inSettings(browser, tells(told)),
    })),
    { name: "what each mode does", play: inSettings(browser, describesModes) },
    { name: "the mode of drafts", play: inSettings(browser, reachesDrafts) },
  ];

  const found = await findsRuntime(browser);

  return [
    ...(await playAll(browser, cases)),
    ...found.map((fault) => `a runtime installed later: ${fault}`),
  ];
}
